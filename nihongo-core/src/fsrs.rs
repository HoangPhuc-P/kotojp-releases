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

/// Compute retrievability R(t, S) in [0, 1].
pub fn retrievability(elapsed_days: i32, stability: f64) -> f64 {
    if stability <= 0.0 {
        return 0.0;
    }
    let t = (elapsed_days.max(0)) as f64;
    (1.0 + FSRS_FACTOR * t / stability).powf(FSRS_DECAY)
}

/// Convert stability S to next interval in days for target retention.
pub fn next_interval(stability: f64) -> i32 {
    let raw = (stability / FSRS_FACTOR) * (REQUEST_RETENTION.powf(1.0 / FSRS_DECAY) - 1.0);
    (raw.round() as i32).clamp(1, MAX_INTERVAL_DAYS)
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
    let d0_easy_good = init_difficulty(ReviewRating::Easy);
    let reverted = FSRS5_WEIGHTS[7] * d0_easy_good + (1.0 - FSRS5_WEIGHTS[7]) * d_prime;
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

/// Apply one FSRS v5 review at `now_sec` (Unix seconds) and return the updated `SrsCardRecord`.
pub fn schedule_review(card: &SrsCardRecord, rating: ReviewRating, now_sec: i64) -> SrsCardRecord {
    let mut next = card.clone();
    let state = CardState::from_i32(card.state);

    let elapsed_days = if card.last_review > 0 && now_sec > card.last_review {
        ((now_sec - card.last_review) / 86_400) as i32
    } else {
        0
    };

    let (new_stability, new_difficulty, new_state, scheduled_days, due_offset_sec) = match state {
        CardState::New => {
            let s = init_stability(rating);
            let d = init_difficulty(rating);
            match rating {
                ReviewRating::Again => (s, d, CardState::Learning, 0, 60), // 1 min
                ReviewRating::Hard => (s, d, CardState::Learning, 0, 600), // 10 min
                ReviewRating::Good => {
                    let days = next_interval(s).max(1);
                    (s, d, CardState::Review, days, days as i64 * 86_400)
                }
                ReviewRating::Easy => {
                    let days = next_interval(s).max(4);
                    (s, d, CardState::Review, days, days as i64 * 86_400)
                }
            }
        }
        CardState::Learning | CardState::Relearning => {
            let s = if card.stability <= 0.0 {
                init_stability(rating)
            } else if elapsed_days == 0 {
                short_term_stability(card.stability, rating)
            } else {
                let r = retrievability(elapsed_days, card.stability);
                if rating == ReviewRating::Again {
                    forget_stability(card.difficulty.max(1.0), card.stability, r)
                } else {
                    recall_stability(card.difficulty.max(1.0), card.stability, r, rating)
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
                    let days =
                        next_interval(s).max(if rating == ReviewRating::Easy { 3 } else { 1 });
                    (s, d, CardState::Review, days, days as i64 * 86_400)
                }
            }
        }
        CardState::Review => {
            let r = retrievability(elapsed_days, card.stability.max(0.1));
            let d = next_difficulty(card.difficulty.max(1.0), rating);
            if rating == ReviewRating::Again {
                let s = forget_stability(d, card.stability.max(0.1), r);
                (s, d, CardState::Relearning, 0, 300) // 5 min relearn
            } else {
                let s = if elapsed_days == 0 {
                    short_term_stability(card.stability.max(0.1), rating)
                } else {
                    recall_stability(d, card.stability.max(0.1), r, rating)
                };
                let mut days = next_interval(s);
                if rating == ReviewRating::Hard {
                    days = days.max(1);
                } else if rating == ReviewRating::Good {
                    days = days.max(card.scheduled_days + 1).min(MAX_INTERVAL_DAYS);
                } else if rating == ReviewRating::Easy {
                    days = days.max(card.scheduled_days + 2).min(MAX_INTERVAL_DAYS);
                }
                (s, d, CardState::Review, days, days as i64 * 86_400)
            }
        }
    };

    next.state = new_state as i32;
    next.stability = new_stability;
    next.difficulty = new_difficulty;
    next.elapsed_days = elapsed_days;
    next.scheduled_days = scheduled_days;
    next.reps = card.reps + 1;
    if rating == ReviewRating::Again && state == CardState::Review {
        next.lapses = card.lapses + 1;
    }
    next.last_review = now_sec;
    next.due_at = now_sec + due_offset_sec;
    next.is_mastered = new_state == CardState::Review && scheduled_days >= 1;
    next.updated_at = now_sec * 1000;
    next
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
            format!("{} tháng", days / 30)
        } else {
            format!("{} ngày", days)
        }
    }
}

pub fn preview_schedule(card: &SrsCardRecord, now_sec: i64) -> SchedulePreview {
    let a = schedule_review(card, ReviewRating::Again, now_sec);
    let h = schedule_review(card, ReviewRating::Hard, now_sec);
    let g = schedule_review(card, ReviewRating::Good, now_sec);
    let e = schedule_review(card, ReviewRating::Easy, now_sec);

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
