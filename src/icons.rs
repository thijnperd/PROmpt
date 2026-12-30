//! Small vector icons painted with egui primitives. No icon font needed.

use eframe::egui::{Color32, Painter, Pos2, Rect, Rounding, Shape, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Prompt,
    Book,
    Sources,
    Sliders,
    Gear,
    Copy,
    Download,
    Check,
    Search,
    Plus,
    X,
    External,
    Calendar,
    ChevronDown,
    Lock,
    Spark,
    Trash,
    ArrowUp,
    Heart,
    Star,
}

pub fn paint(p: &Painter, icon: Icon, rect: Rect, color: Color32, width: f32) {
    let s = rect.width().min(rect.height());
    let origin = rect.center() - Vec2::splat(s * 0.5);
    let pt = |x: f32, y: f32| Pos2::new(origin.x + x * s, origin.y + y * s);
    let stroke = Stroke::new(width, color);
    let line = |pts: &[(f32, f32)]| {
        let points: Vec<Pos2> = pts.iter().map(|(x, y)| pt(*x, *y)).collect();
        p.add(Shape::line(points, stroke));
    };
    let seg = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment([pt(a.0, a.1), pt(b.0, b.1)], stroke);
    };
    let circle_pt = |c: (f32, f32), r: f32| pt(c.0, c.1).lerp(pt(c.0 + r, c.1), 1.0);

    match icon {
        Icon::Prompt => {
            line(&[(0.25, 0.2), (0.56, 0.5), (0.25, 0.8)]);
            seg((0.62, 0.8), (0.84, 0.8));
        }
        Icon::Book => {
            p.rect_stroke(
                Rect::from_min_max(pt(0.2, 0.14), pt(0.8, 0.86)),
                Rounding::same(s * 0.08),
                stroke,
            );
            seg((0.38, 0.14), (0.38, 0.86));
            seg((0.5, 0.34), (0.7, 0.34));
            seg((0.5, 0.5), (0.7, 0.5));
        }
        Icon::Sources => {
            for y in [0.26_f32, 0.5, 0.74] {
                p.circle_filled(pt(0.2, y), width * 0.95, color);
                seg((0.36, y), (0.84, y));
            }
        }
        Icon::Sliders => {
            for (y, x) in [(0.26_f32, 0.36_f32), (0.5, 0.66), (0.74, 0.44)] {
                seg((0.14, y), (0.86, y));
                p.circle_filled(pt(x, y), width * 1.7, color);
            }
        }
        Icon::Gear => {
            p.circle_stroke(pt(0.5, 0.5), s * 0.17, stroke);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let inner = pt(0.5 + a.cos() * 0.25, 0.5 + a.sin() * 0.25);
                let outer = pt(0.5 + a.cos() * 0.4, 0.5 + a.sin() * 0.4);
                p.line_segment([inner, outer], stroke);
            }
        }
        Icon::Copy => {
            p.rect_stroke(
                Rect::from_min_max(pt(0.34, 0.14), pt(0.84, 0.64)),
                Rounding::same(s * 0.08),
                stroke,
            );
            p.rect_stroke(
                Rect::from_min_max(pt(0.16, 0.34), pt(0.66, 0.86)),
                Rounding::same(s * 0.08),
                stroke,
            );
        }
        Icon::Download => {
            seg((0.5, 0.14), (0.5, 0.62));
            line(&[(0.32, 0.46), (0.5, 0.64), (0.68, 0.46)]);
            line(&[(0.18, 0.7), (0.18, 0.84), (0.82, 0.84), (0.82, 0.7)]);
        }
        Icon::Check => {
            line(&[(0.18, 0.52), (0.42, 0.76), (0.82, 0.26)]);
        }
        Icon::Search => {
            p.circle_stroke(pt(0.43, 0.43), s * 0.25, stroke);
            seg((0.62, 0.62), (0.85, 0.85));
        }
        Icon::Plus => {
            seg((0.5, 0.2), (0.5, 0.8));
            seg((0.2, 0.5), (0.8, 0.5));
        }
        Icon::X => {
            seg((0.22, 0.22), (0.78, 0.78));
            seg((0.78, 0.22), (0.22, 0.78));
        }
        Icon::External => {
            line(&[(0.36, 0.18), (0.82, 0.18), (0.82, 0.64)]);
            seg((0.82, 0.18), (0.42, 0.58));
            line(&[(0.32, 0.38), (0.18, 0.38), (0.18, 0.82), (0.62, 0.82), (0.62, 0.68)]);
        }
        Icon::Calendar => {
            p.rect_stroke(
                Rect::from_min_max(pt(0.14, 0.24), pt(0.86, 0.84)),
                Rounding::same(s * 0.1),
                stroke,
            );
            seg((0.14, 0.44), (0.86, 0.44));
            seg((0.34, 0.12), (0.34, 0.3));
            seg((0.66, 0.12), (0.66, 0.3));
        }
        Icon::ChevronDown => {
            line(&[(0.24, 0.38), (0.5, 0.64), (0.76, 0.38)]);
        }
        Icon::Lock => {
            p.rect_stroke(
                Rect::from_min_max(pt(0.24, 0.46), pt(0.76, 0.86)),
                Rounding::same(s * 0.08),
                stroke,
            );
            line(&[(0.34, 0.46), (0.34, 0.32), (0.42, 0.2), (0.58, 0.2), (0.66, 0.32), (0.66, 0.46)]);
        }
        Icon::Spark => {
            line(&[
                (0.5, 0.06),
                (0.6, 0.4),
                (0.94, 0.5),
                (0.6, 0.6),
                (0.5, 0.94),
                (0.4, 0.6),
                (0.06, 0.5),
                (0.4, 0.4),
                (0.5, 0.06),
            ]);
        }
        Icon::Trash => {
            seg((0.18, 0.28), (0.82, 0.28));
            line(&[(0.4, 0.28), (0.4, 0.16), (0.6, 0.16), (0.6, 0.28)]);
            line(&[(0.27, 0.28), (0.32, 0.86), (0.68, 0.86), (0.73, 0.28)]);
            seg((0.43, 0.42), (0.45, 0.72));
            seg((0.57, 0.42), (0.55, 0.72));
        }
        Icon::ArrowUp => {
            seg((0.5, 0.82), (0.5, 0.22));
            line(&[(0.26, 0.46), (0.5, 0.2), (0.74, 0.46)]);
        }
        Icon::Heart => {
            let c = pt(0.5, 0.6);
            p.circle_filled(pt(0.33, 0.38), s * 0.17, color);
            p.circle_filled(pt(0.67, 0.38), s * 0.17, color);
            p.add(Shape::convex_polygon(
                vec![pt(0.19, 0.48), pt(0.81, 0.48), c],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Star => {
            line(&[
                (0.5, 0.08),
                (0.62, 0.38),
                (0.94, 0.4),
                (0.69, 0.6),
                (0.78, 0.92),
                (0.5, 0.74),
                (0.22, 0.92),
                (0.31, 0.6),
                (0.06, 0.4),
                (0.38, 0.38),
                (0.5, 0.08),
            ]);
        }
    }
    let _ = circle_pt;
}
