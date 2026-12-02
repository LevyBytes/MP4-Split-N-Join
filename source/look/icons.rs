//! The icons, painted at any size and colour.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Folder,
    Export,
    More,
    /// One frame back or forward: a chevron.
    Prev,
    Next,
    /// To the split point before or after: a chevron against the split line.
    PrevSplit,
    NextSplit,
    Play,
    Pause,
    Cut,
    Check,
    /// Something to add: a plus.
    Plus,
    Close,
    Film,
    /// Opens a list below (Split Parts' video), or slides a pane up (Join Parts).
    Down,
    Up,
    /// Move a part earlier or later in the join: an arrow.
    Left,
    Right,
    /// Something to drag: two columns of dots.
    Grip,
}

/// An icon drawn on a 24 unit grid into a square of `size` around `c`.
pub fn icon(painter: &egui::Painter, icon: Icon, c: Pos2, size: f32, color: Color32) {
    let k = size / 24.0;
    let at = |x: f32, y: f32| pos2(c.x + (x - 12.0) * k, c.y + (y - 12.0) * k);
    let s = Stroke::new((2.0 * k).max(1.2), color);
    let line = |pts: &[(f32, f32)]| Shape::line(pts.iter().map(|&(x, y)| at(x, y)).collect(), s);
    match icon {
        Icon::Folder => {
            painter.add(Shape::closed_line([(3.0, 6.0), (9.0, 6.0), (11.0, 8.0), (21.0, 8.0), (21.0, 19.0), (3.0, 19.0)].iter().map(|&(x, y)| at(x, y)).collect(), s));
        }
        Icon::Export => {
            painter.add(line(&[(12.0, 4.0), (12.0, 15.0)]));
            painter.add(line(&[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)]));
            painter.add(line(&[(5.0, 20.0), (19.0, 20.0)]));
        }
        Icon::More => {
            for x in [5.0, 12.0, 19.0] {
                painter.circle_filled(at(x, 12.0), 1.8 * k, color);
            }
        }
        Icon::Prev => {
            painter.add(line(&[(15.0, 6.0), (9.0, 12.0), (15.0, 18.0)]));
        }
        Icon::Next => {
            painter.add(line(&[(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)]));
        }
        Icon::PrevSplit => {
            painter.add(line(&[(6.0, 4.0), (6.0, 20.0)]));
            painter.add(line(&[(17.0, 6.0), (11.0, 12.0), (17.0, 18.0)]));
        }
        Icon::NextSplit => {
            painter.add(line(&[(18.0, 4.0), (18.0, 20.0)]));
            painter.add(line(&[(7.0, 6.0), (13.0, 12.0), (7.0, 18.0)]));
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(vec![at(8.0, 5.5), at(19.0, 12.0), at(8.0, 18.5)], color, Stroke::NONE));
        }
        Icon::Pause => {
            painter.rect_filled(Rect::from_min_max(at(7.0, 5.0), at(10.0, 19.0)), 1.0, color);
            painter.rect_filled(Rect::from_min_max(at(14.0, 5.0), at(17.0, 19.0)), 1.0, color);
        }
        Icon::Cut => {
            painter.circle_stroke(at(6.0, 6.0), 3.0 * k, s);
            painter.circle_stroke(at(6.0, 18.0), 3.0 * k, s);
            painter.add(line(&[(20.0, 4.0), (8.1, 15.9)]));
            painter.add(line(&[(14.5, 14.5), (20.0, 20.0)]));
            painter.add(line(&[(8.1, 8.1), (12.0, 12.0)]));
        }
        Icon::Check => {
            painter.add(Shape::line(vec![at(5.0, 12.0), at(10.0, 17.0), at(19.0, 7.0)], Stroke::new((3.0 * k).max(1.5), color)));
        }
        Icon::Plus => {
            painter.add(line(&[(12.0, 5.0), (12.0, 19.0)]));
            painter.add(line(&[(5.0, 12.0), (19.0, 12.0)]));
        }
        Icon::Close => {
            painter.add(line(&[(6.0, 6.0), (18.0, 18.0)]));
            painter.add(line(&[(18.0, 6.0), (6.0, 18.0)]));
        }
        Icon::Film => {
            let s = Stroke::new((1.5 * k).max(1.0), color);
            painter.rect_stroke(Rect::from_min_max(at(3.0, 5.0), at(21.0, 19.0)), 2.0 * k, s, StrokeKind::Middle);
            for (a, b) in [((7.0, 5.0), (7.0, 19.0)), ((17.0, 5.0), (17.0, 19.0)), ((3.0, 9.0), (7.0, 9.0)), ((3.0, 15.0), (7.0, 15.0)), ((17.0, 9.0), (21.0, 9.0)), ((17.0, 15.0), (21.0, 15.0))] {
                painter.line_segment([at(a.0, a.1), at(b.0, b.1)], s);
            }
        }
        Icon::Down => {
            painter.add(line(&[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)]));
        }
        Icon::Up => {
            painter.add(line(&[(6.0, 15.0), (12.0, 9.0), (18.0, 15.0)]));
        }
        Icon::Left => {
            painter.add(line(&[(19.0, 12.0), (5.0, 12.0)]));
            painter.add(line(&[(11.0, 6.0), (5.0, 12.0), (11.0, 18.0)]));
        }
        Icon::Right => {
            painter.add(line(&[(5.0, 12.0), (19.0, 12.0)]));
            painter.add(line(&[(13.0, 6.0), (19.0, 12.0), (13.0, 18.0)]));
        }
        Icon::Grip => {
            for (x, y) in [(9.0, 6.0), (15.0, 6.0), (9.0, 12.0), (15.0, 12.0), (9.0, 18.0), (15.0, 18.0)] {
                painter.circle_filled(at(x, y), 1.5 * k, color);
            }
        }
    }
}
