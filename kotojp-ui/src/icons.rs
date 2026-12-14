use egui::{pos2, Painter, Pos2, Rect, Stroke};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiIcon {
    Home,
    Search,
    Layers,
    Book,
    BarChart,
    Speaker,
    SpeakerSlow,
    Star,
    StarFilled,
    Shuffle,
    Flip,
    Pen,
    Sync,
    Sun,
    Moon,
    Check,
    Copy,
    Download,
    Upload,
    Flame,
    Keyboard,
    Play,
    Compare,
    Close,
    ChevronLeft,
    ChevronRight,
    Sparkles,
    Help,
    Target,
    Trash,
}

#[inline]
fn pt(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(
        r.left() + (x / 24.0) * r.width(),
        r.top() + (y / 24.0) * r.height(),
    )
}

fn poly(p: &Painter, r: Rect, pts: &[(f32, f32)], closed: bool, stroke: Stroke) {
    let mapped: Vec<Pos2> = pts.iter().map(|&(x, y)| pt(r, x, y)).collect();
    if closed {
        p.add(egui::Shape::closed_line(mapped, stroke));
    } else {
        p.add(egui::Shape::line(mapped, stroke));
    }
}

fn seg(p: &Painter, r: Rect, x1: f32, y1: f32, x2: f32, y2: f32, stroke: Stroke) {
    p.line_segment([pt(r, x1, y1), pt(r, x2, y2)], stroke);
}

/// Paint a crisp 24x24 normalized vector icon inside `rect`.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: UiIcon, color: egui::Color32) {
    let sw = (rect.width().min(rect.height()) * 0.09).clamp(1.25, 2.4);
    let st = Stroke::new(sw, color);

    match icon {
        UiIcon::Home => {
            poly(
                painter,
                rect,
                &[
                    (3.0, 10.5),
                    (12.0, 3.0),
                    (21.0, 10.5),
                    (21.0, 20.5),
                    (14.5, 20.5),
                    (14.5, 14.0),
                    (9.5, 14.0),
                    (9.5, 20.5),
                    (3.0, 20.5),
                ],
                true,
                st,
            );
        }
        UiIcon::Search => {
            let c = pt(rect, 10.5, 10.5);
            painter.circle_stroke(c, rect.width() * (6.2 / 24.0), st);
            seg(painter, rect, 15.2, 15.2, 20.5, 20.5, st);
        }
        UiIcon::Layers => {
            poly(
                painter,
                rect,
                &[(12.0, 3.0), (2.5, 7.5), (12.0, 12.0), (21.5, 7.5)],
                true,
                st,
            );
            poly(
                painter,
                rect,
                &[(2.5, 12.2), (12.0, 16.7), (21.5, 12.2)],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[(2.5, 16.7), (12.0, 21.2), (21.5, 16.7)],
                false,
                st,
            );
        }
        UiIcon::Book => {
            poly(
                painter,
                rect,
                &[(5.0, 3.0), (19.5, 3.0), (19.5, 21.0), (5.0, 21.0)],
                true,
                st,
            );
            seg(painter, rect, 5.0, 17.5, 19.5, 17.5, st);
            seg(painter, rect, 9.0, 7.5, 15.5, 7.5, st);
        }
        UiIcon::BarChart => {
            seg(painter, rect, 6.0, 20.0, 6.0, 13.5, st);
            seg(painter, rect, 12.0, 20.0, 12.0, 4.5, st);
            seg(painter, rect, 18.0, 20.0, 18.0, 9.5, st);
        }
        UiIcon::Speaker => {
            poly(
                painter,
                rect,
                &[
                    (3.0, 9.0),
                    (7.0, 9.0),
                    (12.0, 5.0),
                    (12.0, 19.0),
                    (7.0, 15.0),
                    (3.0, 15.0),
                ],
                true,
                st,
            );
            poly(
                painter,
                rect,
                &[(15.5, 8.5), (17.2, 12.0), (15.5, 15.5)],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[(18.5, 6.0), (21.0, 12.0), (18.5, 18.0)],
                false,
                st,
            );
        }
        UiIcon::SpeakerSlow => {
            poly(
                painter,
                rect,
                &[
                    (3.0, 9.0),
                    (7.0, 9.0),
                    (12.0, 5.0),
                    (12.0, 19.0),
                    (7.0, 15.0),
                    (3.0, 15.0),
                ],
                true,
                st,
            );
            poly(
                painter,
                rect,
                &[(15.8, 9.0), (17.4, 12.0), (15.8, 15.0)],
                false,
                st,
            );
        }
        UiIcon::Star | UiIcon::StarFilled => {
            let star_pts = [
                (12.0, 2.5),
                (14.9, 8.5),
                (21.5, 9.4),
                (16.7, 14.0),
                (17.9, 20.6),
                (12.0, 17.5),
                (6.1, 20.6),
                (7.3, 14.0),
                (2.5, 9.4),
                (9.1, 8.5),
            ];
            if icon == UiIcon::StarFilled {
                let mapped: Vec<Pos2> = star_pts.iter().map(|&(x, y)| pt(rect, x, y)).collect();
                painter.add(egui::Shape::convex_polygon(
                    mapped.clone(),
                    color,
                    Stroke::NONE,
                ));
                painter.add(egui::Shape::closed_line(mapped, st));
            } else {
                poly(painter, rect, &star_pts, true, st);
            }
        }
        UiIcon::Shuffle => {
            seg(painter, rect, 4.0, 19.0, 20.0, 5.0, st);
            poly(
                painter,
                rect,
                &[(15.5, 5.0), (20.0, 5.0), (20.0, 9.5)],
                false,
                st,
            );
            seg(painter, rect, 4.0, 5.0, 9.5, 9.8, st);
            seg(painter, rect, 14.5, 14.2, 20.0, 19.0, st);
            poly(
                painter,
                rect,
                &[(15.5, 19.0), (20.0, 19.0), (20.0, 14.5)],
                false,
                st,
            );
        }
        UiIcon::Flip => {
            poly(
                painter,
                rect,
                &[
                    (4.0, 11.0),
                    (6.5, 6.5),
                    (12.0, 5.0),
                    (17.5, 6.5),
                    (20.0, 10.0),
                ],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[(20.0, 5.5), (20.0, 10.0), (15.5, 10.0)],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[
                    (20.0, 13.0),
                    (17.5, 17.5),
                    (12.0, 19.0),
                    (6.5, 17.5),
                    (4.0, 14.0),
                ],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[(4.0, 18.5), (4.0, 14.0), (8.5, 14.0)],
                false,
                st,
            );
        }
        UiIcon::Pen => {
            poly(
                painter,
                rect,
                &[
                    (4.0, 20.0),
                    (5.0, 15.5),
                    (16.5, 4.0),
                    (20.0, 7.5),
                    (8.5, 19.0),
                ],
                true,
                st,
            );
            seg(painter, rect, 13.0, 20.0, 20.5, 20.0, st);
        }
        UiIcon::Sync => {
            poly(
                painter,
                rect,
                &[
                    (4.0, 9.0),
                    (7.5, 5.0),
                    (13.0, 4.5),
                    (18.5, 7.0),
                    (20.0, 10.0),
                ],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[(4.0, 4.5), (4.0, 9.0), (8.5, 9.0)],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[
                    (20.0, 15.0),
                    (16.5, 19.0),
                    (11.0, 19.5),
                    (5.5, 17.0),
                    (4.0, 14.0),
                ],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[(20.0, 19.5), (20.0, 15.0), (15.5, 15.0)],
                false,
                st,
            );
        }
        UiIcon::Sun => {
            painter.circle_stroke(pt(rect, 12.0, 12.0), rect.width() * (4.2 / 24.0), st);
            for (x1, y1, x2, y2) in [
                (12.0, 2.5, 12.0, 5.0),
                (12.0, 19.0, 12.0, 21.5),
                (2.5, 12.0, 5.0, 12.0),
                (19.0, 12.0, 21.5, 12.0),
                (5.2, 5.2, 7.0, 7.0),
                (17.0, 17.0, 18.8, 18.8),
                (5.2, 18.8, 7.0, 17.0),
                (17.0, 7.0, 18.8, 5.2),
            ] {
                seg(painter, rect, x1, y1, x2, y2, st);
            }
        }
        UiIcon::Moon => {
            poly(
                painter,
                rect,
                &[
                    (19.5, 14.5),
                    (15.5, 19.5),
                    (9.5, 20.0),
                    (4.5, 15.5),
                    (4.5, 9.0),
                    (9.5, 4.0),
                    (12.0, 4.0),
                    (10.5, 8.5),
                    (13.0, 13.0),
                    (17.5, 14.5),
                ],
                true,
                st,
            );
        }
        UiIcon::Check => {
            poly(
                painter,
                rect,
                &[(4.5, 12.5), (9.5, 17.5), (19.5, 6.5)],
                false,
                st,
            );
        }
        UiIcon::Copy => {
            poly(
                painter,
                rect,
                &[(9.0, 9.0), (20.0, 9.0), (20.0, 20.0), (9.0, 20.0)],
                true,
                st,
            );
            poly(
                painter,
                rect,
                &[
                    (5.5, 15.0),
                    (4.0, 15.0),
                    (4.0, 4.0),
                    (15.0, 4.0),
                    (15.0, 5.5),
                ],
                false,
                st,
            );
        }
        UiIcon::Download => {
            seg(painter, rect, 12.0, 4.0, 12.0, 15.5, st);
            poly(
                painter,
                rect,
                &[(7.5, 11.5), (12.0, 16.0), (16.5, 11.5)],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[(4.0, 17.0), (4.0, 20.0), (20.0, 20.0), (20.0, 17.0)],
                false,
                st,
            );
        }
        UiIcon::Upload => {
            seg(painter, rect, 12.0, 15.5, 12.0, 4.0, st);
            poly(
                painter,
                rect,
                &[(7.5, 8.5), (12.0, 4.0), (16.5, 8.5)],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[(4.0, 17.0), (4.0, 20.0), (20.0, 20.0), (20.0, 17.0)],
                false,
                st,
            );
        }
        UiIcon::Flame => {
            poly(
                painter,
                rect,
                &[
                    (12.0, 3.0),
                    (16.5, 8.5),
                    (18.5, 13.5),
                    (16.5, 18.5),
                    (12.0, 21.0),
                    (7.5, 18.5),
                    (5.5, 13.5),
                    (8.0, 8.0),
                ],
                true,
                st,
            );
            poly(
                painter,
                rect,
                &[(12.0, 11.0), (14.2, 14.5), (12.0, 18.0), (9.8, 14.5)],
                true,
                st,
            );
        }
        UiIcon::Keyboard => {
            poly(
                painter,
                rect,
                &[(3.0, 6.0), (21.0, 6.0), (21.0, 18.0), (3.0, 18.0)],
                true,
                st,
            );
            for x in [6.5, 10.0, 13.5, 17.0] {
                seg(painter, rect, x, 10.0, x + 0.8, 10.0, st);
            }
            seg(painter, rect, 7.0, 14.5, 17.0, 14.5, st);
        }
        UiIcon::Play => {
            let pts = [
                pt(rect, 7.0, 5.0),
                pt(rect, 19.5, 12.0),
                pt(rect, 7.0, 19.0),
            ];
            painter.add(egui::Shape::convex_polygon(
                pts.to_vec(),
                color,
                Stroke::NONE,
            ));
        }
        UiIcon::Compare => {
            seg(painter, rect, 12.0, 4.0, 12.0, 20.0, st);
            poly(
                painter,
                rect,
                &[(8.5, 7.5), (4.0, 12.0), (8.5, 16.5)],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[(15.5, 7.5), (20.0, 12.0), (15.5, 16.5)],
                false,
                st,
            );
        }
        UiIcon::Close => {
            seg(painter, rect, 6.0, 6.0, 18.0, 18.0, st);
            seg(painter, rect, 18.0, 6.0, 6.0, 18.0, st);
        }
        UiIcon::ChevronLeft => {
            poly(
                painter,
                rect,
                &[(15.0, 5.5), (8.5, 12.0), (15.0, 18.5)],
                false,
                st,
            );
        }
        UiIcon::ChevronRight => {
            poly(
                painter,
                rect,
                &[(9.0, 5.5), (15.5, 12.0), (9.0, 18.5)],
                false,
                st,
            );
        }
        UiIcon::Sparkles => {
            seg(painter, rect, 12.0, 3.0, 12.0, 21.0, st);
            seg(painter, rect, 3.0, 12.0, 21.0, 12.0, st);
            seg(painter, rect, 6.5, 6.5, 17.5, 17.5, st);
            seg(painter, rect, 17.5, 6.5, 6.5, 17.5, st);
        }
        UiIcon::Help => {
            painter.circle_stroke(pt(rect, 12.0, 12.0), rect.width() * (9.0 / 24.0), st);
            poly(
                painter,
                rect,
                &[
                    (9.5, 9.0),
                    (11.5, 7.5),
                    (14.2, 8.5),
                    (14.0, 11.2),
                    (12.0, 12.5),
                    (12.0, 14.2),
                ],
                false,
                st,
            );
            painter.circle_filled(pt(rect, 12.0, 17.0), sw * 0.8, color);
        }
        UiIcon::Target => {
            painter.circle_stroke(pt(rect, 12.0, 12.0), rect.width() * (8.8 / 24.0), st);
            painter.circle_stroke(pt(rect, 12.0, 12.0), rect.width() * (4.8 / 24.0), st);
            painter.circle_filled(pt(rect, 12.0, 12.0), sw * 1.1, color);
        }
        UiIcon::Trash => {
            seg(painter, rect, 4.0, 6.5, 20.0, 6.5, st);
            poly(
                painter,
                rect,
                &[(9.0, 6.5), (9.0, 4.0), (15.0, 4.0), (15.0, 6.5)],
                false,
                st,
            );
            poly(
                painter,
                rect,
                &[(6.5, 6.5), (7.5, 20.0), (16.5, 20.0), (17.5, 6.5)],
                false,
                st,
            );
        }
    }
}
