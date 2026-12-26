use crate::models::{CardState, ReviewRating, SchedulePreview, SrsCardRecord};

/// FSRS v5 default 19 weights.
pub const FSRS5_WEIGHTS: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925,
    1.9395, 0.11, 0.29605, 2.2698, 0.2315, 2.9898, 0.51655, 0.6621,
];

const FSRS_FACTOR: f64 = 19.0 / 81.0;
const FSRS_DECAY: f64 = -0.5;
const REQUEST_RETENTION: f64 = 0.90;
const MAX_INTERVAL_DAYS: i32 = 36500;
/// Number of scheduled days before an actively reviewed card is automatically marked mastered.
pub const MASTERED_INTERVAL_DAYS: i32 = 14;

/// Compute retrievability R(t, S) in [0, 1] using fractional elapsed days.
pub fn retrievability(elapsed_days: f64, stability: f64) -> f64 {
    if stability <= 0.0 {
        return 0.0;
    }
    let t = elapsed_days.max(0.0);
    (1.0 + FSRS_FACTOR * t / stability).powf(FSRS_DECAY)
}

/// Convert stability S to next interval in days for target retention.
pub fn next_interval_with_retention(stability: f64, request_retention: f64) -> i32 {
    let ret = request_retention.clamp(0.75, 0.97);
    let raw = (stability / FSRS_FACTOR) * (ret.powf(1.0 / FSRS_DECAY) - 1.0);
    (raw.round() as i32).clamp(1, MAX_INTERVAL_DAYS)
}

/// Convert stability S to next interval in days for default 0.90 target retention.
pub fn next_interval(stability: f64) -> i32 {
    next_interval_with_retention(stability, REQUEST_RETENTION)
}

fn init_stability(rating: ReviewRating) -> f64 {
    FSRS5_WEIGHTS[rating.as_i32() as usize - 1].max(0.1)
}

fn init_difficulty(rating: ReviewRating) -> f64 {
    let g = rating.grade_f64();
    let d = FSRS5_WEIGHTS[4] - (FSRS5_WEIGHTS[5] * (g - 1.0)).exp() + 1.0;
    d.clamp(1.0, 10.0)
}

fn next_difficulty(d: f64, rating: ReviewRating) -> f64 {
    let g = rating.grade_f64();
    let delta_d = -FSRS5_WEIGHTS[6] * (g - 3.0);
    let d_prime = d + delta_d * ((10.0 - d) / 9.0);
    let d0_easy = init_difficulty(ReviewRating::Easy);
    let reverted = FSRS5_WEIGHTS[7] * d0_easy + (1.0 - FSRS5_WEIGHTS[7]) * d_prime;
    reverted.clamp(1.0, 10.0)
}

fn short_term_stability(s: f64, rating: ReviewRating) -> f64 {
    let g = rating.grade_f64();
    (s * (FSRS5_WEIGHTS[17] * (g - 3.0 + FSRS5_WEIGHTS[18])).exp()).max(0.1)
}

fn recall_stability(d: f64, s: f64, r: f64, rating: ReviewRating) -> f64 {
    let hard_penalty = if rating == ReviewRating::Hard {
        FSRS5_WEIGHTS[15]
    } else {
        1.0
    };
    let easy_bonus = if rating == ReviewRating::Easy {
        FSRS5_WEIGHTS[16]
    } else {
        1.0
    };
    let mult = 1.0
        + FSRS5_WEIGHTS[8].exp()
            * (11.0 - d)
            * s.powf(-FSRS5_WEIGHTS[9])
            * ((FSRS5_WEIGHTS[10] * (1.0 - r)).exp() - 1.0)
            * hard_penalty
            * easy_bonus;
    (s * mult).max(0.1)
}

fn forget_stability(d: f64, s: f64, r: f64) -> f64 {
    let s_forget = FSRS5_WEIGHTS[11]
        * d.powf(-FSRS5_WEIGHTS[12])
        * ((s + 1.0).powf(FSRS5_WEIGHTS[13]) - 1.0)
        * (FSRS5_WEIGHTS[14] * (1.0 - r)).exp();
    s_forget.min(s).max(0.1)
}

/// Apply one FSRS v5 review at `now_sec` (Unix seconds) / `now_ms` (Unix ms)
/// with the requested retention target (default 0.90).
pub fn schedule_review_with_retention(
    card: &SrsCardRecord,
    rating: ReviewRating,
    now_sec: i64,
    now_ms: i64,
    request_retention: f64,
) -> SrsCardRecord {
    let mut next = card.clone();
    let state = CardState::from_i32(card.state);

    let elapsed_days_f = if card.last_review > 0 && now_sec > card.last_review {
        ((now_sec - card.last_review) as f64) / 86_400.0
    } else {
        0.0
    };
    let elapsed_days_i = elapsed_days_f.floor() as i32;

    let (new_stability, new_difficulty, new_state, scheduled_days, due_offset_sec) = match state {
        CardState::New => {
            let s = init_stability(rating);
            let d = init_difficulty(rating);
            match rating {
                ReviewRating::Again => (s, d, CardState::Learning, 0, 60),
                ReviewRating::Hard => (s, d, CardState::Learning, 0, 600),
                ReviewRating::Good => {
                    let days = next_interval_with_retention(s, request_retention).max(1);
                    (s, d, CardState::Review, days, days as i64 * 86_400)
                }
                ReviewRating::Easy => {
                    let days = next_interval_with_retention(s, request_retention).max(4);
                    (s, d, CardState::Review, days, days as i64 * 86_400)
                }
            }
        }
        CardState::Learning | CardState::Relearning => {
            let prior_d = card.difficulty.clamp(1.0, 10.0);
            let s = if card.stability <= 0.0 {
                init_stability(rating)
            } else if elapsed_days_f < 0.5 {
                short_term_stability(card.stability, rating)
            } else {
                let r = retrievability(elapsed_days_f, card.stability);
                if rating == ReviewRating::Again {
                    forget_stability(prior_d, card.stability, r)
                } else {
                    recall_stability(prior_d, card.stability, r, rating)
                }
            };
            let d = if card.difficulty <= 0.0 {
                init_difficulty(rating)
            } else {
                next_difficulty(card.difficulty, rating)
            };
            match rating {
                ReviewRating::Again => (s, d, state, 0, 60),
                ReviewRating::Hard => (s, d, state, 0, 600),
                ReviewRating::Good | ReviewRating::Easy => {
                    let days = next_interval_with_retention(s, request_retention)
                        .max(if rating == ReviewRating::Easy { 3 } else { 1 });
                    (s, d, CardState::Review, days, days as i64 * 86_400)
                }
            }
        }
        CardState::Review => {
            let prior_s = card.stability.max(0.1);
            let prior_d = if card.difficulty <= 0.0 {
                5.0
            } else {
                card.difficulty.clamp(1.0, 10.0)
            };
            let r = retrievability(elapsed_days_f, prior_s);
            let d = next_difficulty(prior_d, rating);
            if rating == ReviewRating::Again {
                let s = forget_stability(prior_d, prior_s, r);
                (s, d, CardState::Relearning, 0, 300)
            } else {
                let s = if elapsed_days_f < 0.25 {
                    short_term_stability(prior_s, rating)
                } else {
                    recall_stability(prior_d, prior_s, r, rating)
                };
                let mut days = next_interval_with_retention(s, request_retention);
                if rating == ReviewRating::Hard {
                    days = days.clamp(1, MAX_INTERVAL_DAYS);
                } else if rating == ReviewRating::Good {
                    days = days
                        .max(card.scheduled_days.saturating_add(1))
                        .min(MAX_INTERVAL_DAYS);
                } else if rating == ReviewRating::Easy {
                    days = days
                        .max(card.scheduled_days.saturating_add(2))
                        .min(MAX_INTERVAL_DAYS);
                }
                (s, d, CardState::Review, days, days as i64 * 86_400)
            }
        }
    };

    next.state = new_state as i32;
    next.stability = new_stability;
    next.difficulty = new_difficulty;
    next.elapsed_days = elapsed_days_i;
    next.scheduled_days = scheduled_days;
    next.reps = card.reps.saturating_add(1);
    if rating == ReviewRating::Again && state == CardState::Review {
        next.lapses = card.lapses.saturating_add(1);
    }
    next.last_review = now_sec;
    next.due_at = now_sec.saturating_add(due_offset_sec);
    next.is_mastered = new_state == CardState::Review && scheduled_days >= MASTERED_INTERVAL_DAYS;
    next.updated_at = now_ms;
    next
}

/// Apply one FSRS v5 review using the default 0.90 target retention.
pub fn schedule_review(
    card: &SrsCardRecord,
    rating: ReviewRating,
    now_sec: i64,
    now_ms: i64,
) -> SrsCardRecord {
    schedule_review_with_retention(card, rating, now_sec, now_ms, REQUEST_RETENTION)
}

pub fn format_interval_vi(due_offset_sec: i64) -> String {
    if due_offset_sec < 3600 {
        let mins = (due_offset_sec / 60).max(1);
        format!("{} phút", mins)
    } else if due_offset_sec < 86_400 {
        let hrs = (due_offset_sec / 3600).max(1);
        format!("{} giờ", hrs)
    } else {
        let days = due_offset_sec / 86_400;
        if days >= 365 {
            format!("{:.1} năm", days as f64 / 365.0)
        } else if days >= 30 {
            let months = ((days as f64) / 30.0).round().max(1.0) as i32;
            format!("{} tháng", months)
        } else {
            format!("{} ngày", days)
        }
    }
}

pub fn preview_schedule_with_retention(
    card: &SrsCardRecord,
    now_sec: i64,
    request_retention: f64,
) -> SchedulePreview {
    let now_ms = now_sec.saturating_mul(1000);
    let a = schedule_review_with_retention(
        card,
        ReviewRating::Again,
        now_sec,
        now_ms,
        request_retention,
    );
    let h = schedule_review_with_retention(
        card,
        ReviewRating::Hard,
        now_sec,
        now_ms,
        request_retention,
    );
    let g = schedule_review_with_retention(
        card,
        ReviewRating::Good,
        now_sec,
        now_ms,
        request_retention,
    );
    let e = schedule_review_with_retention(
        card,
        ReviewRating::Easy,
        now_sec,
        now_ms,
        request_retention,
    );

    SchedulePreview {
        again_label: format_interval_vi(a.due_at - now_sec),
        hard_label: format_interval_vi(h.due_at - now_sec),
        good_label: format_interval_vi(g.due_at - now_sec),
        easy_label: format_interval_vi(e.due_at - now_sec),
        again_days: a.scheduled_days,
        hard_days: h.scheduled_days,
        good_days: g.scheduled_days,
        easy_days: e.scheduled_days,
    }
}

pub fn preview_schedule(card: &SrsCardRecord, now_sec: i64) -> SchedulePreview {
    preview_schedule_with_retention(card, now_sec, REQUEST_RETENTION)
}
