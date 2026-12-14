use crate::models::{HandwritingCandidate, KanjiEntry, StrokePoint};

const RESAMPLE_N: usize = 8;

/// Parse an SVG path `d` string (KanjiVG 0..109 space) into sampled 2D points.
pub fn parse_svg_path_points(d: &str) -> Vec<StrokePoint> {
    let tokens = tokenize_svg_path(d);
    let mut pts = Vec::new();
    let mut i = 0usize;
    let mut cmd = 'M';
    let mut cx = 0.0f32;
    let mut cy = 0.0f32;
    let mut start_x = 0.0f32;
    let mut start_y = 0.0f32;
    let mut last_ctrl: Option<(f32, f32)> = None;

    while i < tokens.len() {
        if let Some(c) = tokens[i]
            .chars()
            .next()
            .filter(|ch| ch.is_ascii_alphabetic())
        {
            cmd = c;
            i += 1;
            if cmd == 'Z' || cmd == 'z' {
                pts.push(StrokePoint {
                    x: start_x,
                    y: start_y,
                });
                cx = start_x;
                cy = start_y;
                continue;
            }
        }

        match cmd {
            'M' | 'm' => {
                if i + 1 >= tokens.len() {
                    break;
                }
                let x = parse_f32(&tokens[i]);
                let y = parse_f32(&tokens[i + 1]);
                i += 2;
                if cmd == 'm' {
                    cx += x;
                    cy += y;
                    cmd = 'l';
                } else {
                    cx = x;
                    cy = y;
                    cmd = 'L';
                }
                start_x = cx;
                start_y = cy;
                pts.push(StrokePoint { x: cx, y: cy });
                last_ctrl = None;
            }
            'L' | 'l' => {
                if i + 1 >= tokens.len() {
                    break;
                }
                let x = parse_f32(&tokens[i]);
                let y = parse_f32(&tokens[i + 1]);
                i += 2;
                if cmd == 'l' {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                pts.push(StrokePoint { x: cx, y: cy });
                last_ctrl = None;
            }
            'H' | 'h' => {
                if i >= tokens.len() {
                    break;
                }
                let x = parse_f32(&tokens[i]);
                i += 1;
                if cmd == 'h' {
                    cx += x;
                } else {
                    cx = x;
                }
                pts.push(StrokePoint { x: cx, y: cy });
                last_ctrl = None;
            }
            'V' | 'v' => {
                if i >= tokens.len() {
                    break;
                }
                let y = parse_f32(&tokens[i]);
                i += 1;
                if cmd == 'v' {
                    cy += y;
                } else {
                    cy = y;
                }
                pts.push(StrokePoint { x: cx, y: cy });
                last_ctrl = None;
            }
            'C' | 'c' => {
                if i + 5 >= tokens.len() {
                    break;
                }
                let mut x1 = parse_f32(&tokens[i]);
                let mut y1 = parse_f32(&tokens[i + 1]);
                let mut x2 = parse_f32(&tokens[i + 2]);
                let mut y2 = parse_f32(&tokens[i + 3]);
                let mut x = parse_f32(&tokens[i + 4]);
                let mut y = parse_f32(&tokens[i + 5]);
                i += 6;
                if cmd == 'c' {
                    x1 += cx;
                    y1 += cy;
                    x2 += cx;
                    y2 += cy;
                    x += cx;
                    y += cy;
                }
                sample_cubic((cx, cy), (x1, y1), (x2, y2), (x, y), &mut pts);
                last_ctrl = Some((x2, y2));
                cx = x;
                cy = y;
            }
            'S' | 's' => {
                if i + 3 >= tokens.len() {
                    break;
                }
                let (x1, y1) = match last_ctrl {
                    Some((lx, ly)) => (2.0 * cx - lx, 2.0 * cy - ly),
                    None => (cx, cy),
                };
                let mut x2 = parse_f32(&tokens[i]);
                let mut y2 = parse_f32(&tokens[i + 1]);
                let mut x = parse_f32(&tokens[i + 2]);
                let mut y = parse_f32(&tokens[i + 3]);
                i += 4;
                if cmd == 's' {
                    x2 += cx;
                    y2 += cy;
                    x += cx;
                    y += cy;
                }
                sample_cubic((cx, cy), (x1, y1), (x2, y2), (x, y), &mut pts);
                last_ctrl = Some((x2, y2));
                cx = x;
                cy = y;
            }
            'Q' | 'q' => {
                if i + 3 >= tokens.len() {
                    break;
                }
                let mut x1 = parse_f32(&tokens[i]);
                let mut y1 = parse_f32(&tokens[i + 1]);
                let mut x = parse_f32(&tokens[i + 2]);
                let mut y = parse_f32(&tokens[i + 3]);
                i += 4;
                if cmd == 'q' {
                    x1 += cx;
                    y1 += cy;
                    x += cx;
                    y += cy;
                }
                sample_quad((cx, cy), (x1, y1), (x, y), &mut pts);
                last_ctrl = Some((x1, y1));
                cx = x;
                cy = y;
            }
            _ => {
                i += 1;
            }
        }
    }
    pts
}

fn sample_cubic(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    out: &mut Vec<StrokePoint>,
) {
    for step in 1..=4 {
        let t = step as f32 / 4.0;
        let u = 1.0 - t;
        let x =
            u * u * u * p0.0 + 3.0 * u * u * t * p1.0 + 3.0 * u * t * t * p2.0 + t * t * t * p3.0;
        let y =
            u * u * u * p0.1 + 3.0 * u * u * t * p1.1 + 3.0 * u * t * t * p2.1 + t * t * t * p3.1;
        out.push(StrokePoint { x, y });
    }
}

fn sample_quad(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), out: &mut Vec<StrokePoint>) {
    for step in 1..=4 {
        let t = step as f32 / 4.0;
        let u = 1.0 - t;
        let x = u * u * p0.0 + 2.0 * u * t * p1.0 + t * t * p2.0;
        let y = u * u * p0.1 + 2.0 * u * t * p1.1 + t * t * p2.1;
        out.push(StrokePoint { x, y });
    }
}

fn parse_f32(s: &str) -> f32 {
    s.parse::<f32>().unwrap_or(0.0)
}

fn tokenize_svg_path(d: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = d.chars().collect();
    for &c in &chars {
        if c.is_ascii_alphabetic() && c != 'e' && c != 'E' {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            out.push(c.to_string());
        } else if c == ',' || c.is_ascii_whitespace() {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else if (c == '-' && !cur.is_empty() && !cur.ends_with('e') && !cur.ends_with('E'))
            || (c == '.' && cur.contains('.'))
        {
            out.push(std::mem::take(&mut cur));
            cur.push(c);
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn normalize_and_resample(strokes: &[Vec<StrokePoint>]) -> Vec<Vec<(f32, f32)>> {
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;
    let mut count = 0usize;

    for s in strokes {
        for p in s {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
            count += 1;
        }
    }
    if count == 0 {
        return vec![];
    }

    let w = (max_x - min_x).max(1e-3);
    let h = (max_y - min_y).max(1e-3);
    let scale = w.max(h);
    let ox = min_x - (scale - w) * 0.5;
    let oy = min_y - (scale - h) * 0.5;

    strokes
        .iter()
        .filter(|s| !s.is_empty())
        .map(|s| {
            let norm: Vec<(f32, f32)> = s
                .iter()
                .map(|p| ((p.x - ox) / scale, (p.y - oy) / scale))
                .collect();
            resample_polyline(&norm, RESAMPLE_N)
        })
        .collect()
}

fn resample_polyline(pts: &[(f32, f32)], n: usize) -> Vec<(f32, f32)> {
    if pts.is_empty() {
        return vec![(0.5, 0.5); n];
    }
    if pts.len() == 1 {
        return vec![pts[0]; n];
    }
    let mut seg_lens = Vec::with_capacity(pts.len() - 1);
    let mut total_len = 0.0f32;
    for w in pts.windows(2) {
        let d = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
        seg_lens.push(d);
        total_len += d;
    }
    if total_len < 1e-5 {
        return vec![pts[0]; n];
    }
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let target = (k as f32 / (n - 1) as f32) * total_len;
        let mut acc = 0.0f32;
        let mut placed = false;
        for (idx, &slen) in seg_lens.iter().enumerate() {
            if acc + slen >= target - 1e-6 && slen > 1e-6 {
                let t = ((target - acc) / slen).clamp(0.0, 1.0);
                let x = pts[idx].0 + t * (pts[idx + 1].0 - pts[idx].0);
                let y = pts[idx].1 + t * (pts[idx + 1].1 - pts[idx].1);
                out.push((x, y));
                placed = true;
                break;
            }
            acc += slen;
        }
        if !placed {
            out.push(*pts.last().unwrap());
        }
    }
    out
}

fn stroke_distance(a: &[(f32, f32)], b: &[(f32, f32)]) -> f32 {
    let mut sum = 0.0f32;
    for (p, q) in a.iter().zip(b.iter()) {
        sum += ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt();
    }
    let point_dist = sum / a.len().max(1) as f32;

    // Direction similarity penalty so horizontal vs vertical strokes don't confuse
    let da = (a.last().unwrap().0 - a[0].0, a.last().unwrap().1 - a[0].1);
    let db = (b.last().unwrap().0 - b[0].0, b.last().unwrap().1 - b[0].1);
    let la = (da.0 * da.0 + da.1 * da.1).sqrt().max(1e-4);
    let lb = (db.0 * db.0 + db.1 * db.1).sqrt().max(1e-4);
    let cos = ((da.0 * db.0 + da.1 * db.1) / (la * lb)).clamp(-1.0, 1.0);
    let dir_penalty = (1.0 - cos) * 0.25;

    point_dist + dir_penalty
}

/// Recognize handwritten Kanji from user canvas strokes against database Kanji entries.
pub fn recognize_kanji(
    user_strokes: &[Vec<StrokePoint>],
    candidates: &[KanjiEntry],
    limit: usize,
) -> Vec<HandwritingCandidate> {
    let user_norm = normalize_and_resample(user_strokes);
    if user_norm.is_empty() {
        return vec![];
    }
    let u_len = user_norm.len() as i32;

    let mut scored: Vec<HandwritingCandidate> = Vec::new();
    for k in candidates {
        if k.strokes_svg.is_empty() {
            continue;
        }
        let r_len = k.strokes_svg.len() as i32;
        let diff = (u_len - r_len).abs();
        if diff > 2 && u_len > 2 {
            continue;
        }

        let ref_pts: Vec<Vec<StrokePoint>> = k
            .strokes_svg
            .iter()
            .map(|d| parse_svg_path_points(d))
            .collect();
        let ref_norm = normalize_and_resample(&ref_pts);
        if ref_norm.is_empty() {
            continue;
        }

        let m = user_norm.len().min(ref_norm.len());
        let mut dist_sum = 0.0f32;
        if user_norm.len() == ref_norm.len() {
            for idx in 0..m {
                dist_sum += stroke_distance(&user_norm[idx], &ref_norm[idx]);
            }
            dist_sum /= m as f32;
        } else {
            // Greedy best-match when stroke count differs by 1..2
            for us in &user_norm {
                let best = ref_norm
                    .iter()
                    .map(|rs| stroke_distance(us, rs))
                    .fold(f32::MAX, f32::min);
                dist_sum += best;
            }
            dist_sum /= user_norm.len() as f32;
        }

        let count_penalty = diff as f32 * 0.14;
        let total_err = dist_sum + count_penalty;
        let confidence = (-total_err * 2.3).exp().clamp(0.0, 1.0);

        scored.push(HandwritingCandidate {
            kanji: k.kanji.clone(),
            hanviet: k.hanviet.clone(),
            meaning_vi: k.meaning_vi.clone(),
            stroke_count: k.stroke_count,
            score: confidence,
        });
    }

    scored.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    scored.truncate(limit);
    scored
}

/// Evaluate how accurately a user drew a single reference stroke (0.0 .. 1.0) for Kanji stroke-order practice.
pub fn score_single_stroke(user_stroke: &[StrokePoint], ref_svg_d: &str, canvas_size: f32) -> f32 {
    if user_stroke.len() < 2 || canvas_size <= 0.0 {
        return 0.0;
    }
    let ref_pts = parse_svg_path_points(ref_svg_d);
    if ref_pts.is_empty() {
        return 0.0;
    }
    // Map both into 0..1 space (KanjiVG is 0..109)
    let u: Vec<(f32, f32)> = user_stroke
        .iter()
        .map(|p| (p.x / canvas_size, p.y / canvas_size))
        .collect();
    let r: Vec<(f32, f32)> = ref_pts.iter().map(|p| (p.x / 109.0, p.y / 109.0)).collect();
    let ur = resample_polyline(&u, RESAMPLE_N);
    let rr = resample_polyline(&r, RESAMPLE_N);
    let d = stroke_distance(&ur, &rr);
    (-d * 3.0).exp().clamp(0.0, 1.0)
}
