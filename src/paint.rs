//! Theme-aware painting: surfaces, buttons, switches, text helpers.
//! Every style (Neumorphism, Y2K, McBling, Frutiger Aero) has its own material rules here.

use eframe::egui::{
    self, Color32, FontId, Painter, Pos2, Rect, Response, Rounding, Sense, Shadow, Stroke, Ui, Vec2,
};

use crate::fonts::{self, Role};
use crate::icons::{self, Icon};
use crate::theme::{StyleId, Theme};

pub fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// Returns `c` at `a`/255 opacity as a premultiplied color.
/// Uses egui's gamma-space multiply so alpha blending matches CSS-style overlays
/// (ecolor's `from_rgba_unmultiplied` premultiplies in linear space and washes colors out).
pub fn alpha(c: Color32, a: u8) -> Color32 {
    c.gamma_multiply(a as f32 / 255.0)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(
        l(a.r(), b.r()),
        l(a.g(), b.g()),
        l(a.b(), b.b()),
        l(a.a(), b.a()),
    )
}

/// Paints a keyboard focus ring around a custom-painted control.
/// WCAG 2.4.7: focus must stay visible on every surface, so each style gets its own ring.
pub fn focus_ring(p: &Painter, rect: Rect, radius: f32, style: StyleId, color: Color32) {
    let ring = |grow: f32, width: f32, c: Color32| {
        p.rect_stroke(
            rect.expand(grow),
            Rounding::same((radius + grow).max(0.0)),
            Stroke::new(width, c),
        );
    };
    match style {
        StyleId::Neu => ring(3.0, 2.5, color),
        StyleId::Y2k => {
            ring(1.5, 1.0, alpha(rgb(0, 0, 0), 200));
            ring(3.0, 2.0, color);
        }
        StyleId::McBling => {
            ring(1.5, 2.5, rgb(255, 255, 255));
            ring(3.5, 2.0, color);
        }
        StyleId::Aero => {
            ring(2.0, 3.5, rgb(255, 255, 255));
            ring(2.5, 2.0, color);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    /// Main light pane.
    Panel,
    /// Lighter raised card.
    Card,
    /// Inset input well.
    Well,
    /// Dark widget tray.
    Dark,
    /// Inset well inside a dark tray.
    DarkWell,
    /// Small light chip.
    Chip,
    /// Active chip (filled dark / accent).
    ChipOn,
    /// Accent badge fill.
    AccentPill,
    /// Subtle inset bar (hint rows, directive trays).
    InsetBar,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    /// Accent call to action.
    Primary,
    /// Dark button.
    Dark,
    /// Raised light button.
    Soft,
    /// Text-only button.
    Ghost,
    /// Small chip button.
    Chip,
    /// Active chip button.
    ChipOn,
}

pub struct Skin {
    pub theme: Theme,
    pub style: StyleId,
    pub time: f64,
    pub animate: bool,
}

impl Skin {
    pub fn new(theme: &Theme, time: f64, animate: bool) -> Self {
        Self {
            theme: theme.clone(),
            style: theme.style,
            time,
            animate,
        }
    }

    /// Auto-sized card frame for lists, library cards, and settings tiles.
    pub fn card_frame(&self, radius: f32, padding: f32) -> egui::Frame {
        let t = &self.theme;
        let r = self.round(radius);
        let (fill, stroke, shadow) = match self.style {
            StyleId::Neu => (
                mix(t.panel, t.panel_hi, 0.55),
                Stroke::new(1.0_f32, alpha(Color32::WHITE, 95)),
                Shadow { offset: Vec2::new(6.0, 7.0), blur: 16.0, spread: 0.0, color: alpha(t.shadow.to_opaque(), 85) },
            ),
            StyleId::Y2k => (
                rgb(226, 230, 235),
                Stroke::new(1.0_f32, t.line_strong),
                Shadow { offset: Vec2::new(4.0, 4.0), blur: 0.0, spread: 0.0, color: alpha(rgb(0, 0, 0), 130) },
            ),
            StyleId::McBling => (
                rgb(255, 251, 253),
                Stroke::new(1.8_f32, alpha(t.accent, 215)),
                Shadow { offset: Vec2::new(0.0, 5.0), blur: 12.0, spread: 0.0, color: alpha(t.accent_deep.to_opaque(), 75) },
            ),
            StyleId::Aero => (
                alpha(Color32::WHITE, 155),
                Stroke::new(1.0_f32, alpha(Color32::WHITE, 220)),
                Shadow { offset: Vec2::new(0.0, 9.0), blur: 20.0, spread: 0.0, color: alpha(t.shadow.to_opaque(), 70) },
            ),
        };
        egui::Frame::none()
            .fill(fill)
            .stroke(stroke)
            .rounding(r)
            .shadow(shadow)
            .inner_margin(egui::Margin::same(padding))
    }

    /// Dark card frame for auto-sized dark cards.
    pub fn dark_frame(&self, radius: f32, padding: f32) -> egui::Frame {
        let t = &self.theme;
        let r = self.round(radius);
        let (fill, stroke, shadow) = match self.style {
            StyleId::Neu => (
                t.dark,
                Stroke::new(1.0_f32, alpha(Color32::WHITE, 24)),
                Shadow { offset: Vec2::new(8.0, 10.0), blur: 24.0, spread: 0.0, color: alpha(t.shadow.to_opaque(), 140) },
            ),
            StyleId::Y2k => (
                rgb(8, 13, 19),
                Stroke::new(1.0_f32, alpha(t.accent_hi, 80)),
                Shadow { offset: Vec2::new(5.0, 5.0), blur: 0.0, spread: 0.0, color: alpha(rgb(0, 0, 0), 160) },
            ),
            StyleId::McBling => (
                t.dark,
                Stroke::new(2.0_f32, t.red),
                Shadow { offset: Vec2::new(0.0, 6.0), blur: 14.0, spread: 0.0, color: alpha(t.red.to_opaque(), 95) },
            ),
            StyleId::Aero => (
                t.dark,
                Stroke::new(1.0_f32, alpha(Color32::WHITE, 115)),
                Shadow { offset: Vec2::new(0.0, 11.0), blur: 24.0, spread: 0.0, color: alpha(t.shadow.to_opaque(), 100) },
            ),
        };
        egui::Frame::none()
            .fill(fill)
            .stroke(stroke)
            .rounding(r)
            .shadow(shadow)
            .inner_margin(egui::Margin::same(padding))
    }

    /// Inset frame for directive / code blocks inside cards.
    pub fn well_frame(&self, radius: f32, padding: f32) -> (egui::Frame, Color32, Color32) {
        let t = &self.theme;
        let r = self.round(radius);
        match self.style {
            StyleId::Y2k => (
                egui::Frame::none()
                    .fill(rgb(7, 12, 18))
                    .stroke(Stroke::new(1.0_f32, alpha(t.accent_hi, 70)))
                    .rounding(r)
                    .inner_margin(egui::Margin::same(padding)),
                t.accent_hi,
                t.on_dark_body,
            ),
            StyleId::Neu => (
                egui::Frame::none()
                    .fill(t.well)
                    .stroke(Stroke::new(1.0_f32, alpha(rgb(120, 130, 145), 45)))
                    .rounding(r)
                    .inner_margin(egui::Margin::same(padding)),
                t.accent_deep,
                t.ink_2,
            ),
            StyleId::McBling => (
                egui::Frame::none()
                    .fill(rgb(255, 240, 248))
                    .stroke(Stroke::new(1.2_f32, alpha(t.accent, 140)))
                    .rounding(r)
                    .inner_margin(egui::Margin::same(padding)),
                t.accent_deep,
                t.ink_2,
            ),
            StyleId::Aero => (
                egui::Frame::none()
                    .fill(alpha(Color32::WHITE, 125))
                    .stroke(Stroke::new(1.0_f32, alpha(Color32::WHITE, 205)))
                    .rounding(r)
                    .inner_margin(egui::Margin::same(padding)),
                t.accent_deep,
                t.ink_2,
            ),
        }
    }

    pub fn font(&self, role: Role, size: f32) -> FontId {
        fonts::font(self.style, role, size)
    }

    pub fn round(&self, r: f32) -> Rounding {
        Rounding::same(r.max(0.0))
    }

    /// Corner-bracket HUD marks.
    pub fn brackets(&self, p: &Painter, rect: Rect, color: Color32, len: f32, width: f32) {
        let s = Stroke::new(width, color);
        let c = [
            (rect.left_top(), Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)),
            (rect.right_top(), Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0)),
            (rect.left_bottom(), Vec2::new(1.0, 0.0), Vec2::new(0.0, -1.0)),
            (rect.right_bottom(), Vec2::new(-1.0, 0.0), Vec2::new(0.0, -1.0)),
        ];
        for (corner, dx, dy) in c {
            p.line_segment([corner, corner + dx * len], s);
            p.line_segment([corner, corner + dy * len], s);
        }
    }

    pub fn top_cap(&self, p: &Painter, rect: Rect, r: Rounding, frac: f32, color: Color32) {
        let h = rect.height() * frac.clamp(0.0, 1.0);
        if h <= 0.0 {
            return;
        }
        let cap = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, rect.min.y + h));
        p.rect_filled(
            cap,
            Rounding {
                nw: r.nw,
                ne: r.ne,
                sw: 0.0,
                se: 0.0,
            },
            color,
        );
    }

    pub fn bottom_cap(&self, p: &Painter, rect: Rect, r: Rounding, frac: f32, color: Color32) {
        let h = rect.height() * frac.clamp(0.0, 1.0);
        if h <= 0.0 {
            return;
        }
        let cap = Rect::from_min_max(Pos2::new(rect.min.x, rect.max.y - h), rect.max);
        p.rect_filled(
            cap,
            Rounding {
                nw: 0.0,
                ne: 0.0,
                sw: r.sw,
                se: r.se,
            },
            color,
        );
    }

    fn shadow(&self, p: &Painter, rect: Rect, r: Rounding, offset: Vec2, blur: f32, color: Color32) {
        p.add(
            Shadow {
                offset,
                blur,
                spread: 0.0,
                color,
            }
            .as_shape(rect, r),
        );
    }

    fn edge(&self, p: &Painter, rect: Rect, r: Rounding, inset: f32, width: f32, color: Color32) {
        let rr = Rounding::same((r.nw - inset).max(0.0));
        p.rect_stroke(rect.shrink(inset), rr, Stroke::new(width, color));
    }

    /// Static HUD scanlines for dark Y2K surfaces only. Never behind light-panel text.
    fn scanlines(&self, p: &Painter, rect: Rect, color: Color32) {
        let area = rect.shrink2(Vec2::new(1.5, 2.0)).intersect(p.clip_rect());
        if area.height() < 4.0 || area.width() < 4.0 {
            return;
        }
        let clip = p.with_clip_rect(area);
        let s = Stroke::new(1.0_f32, color);
        let mut y = area.min.y + 3.0;
        while y < area.max.y {
            clip.line_segment([Pos2::new(area.min.x, y), Pos2::new(area.max.x, y)], s);
            y += 3.0;
        }
    }

    /// Paints the material for a surface kind.
    pub fn surface(&self, p: &Painter, rect: Rect, radius: f32, kind: Surface) {
        if !rect.is_positive() {
            return;
        }
        let r = self.round(radius);
        let t = &self.theme;
        match (self.style, kind) {
            // ---------------- PANEL ----------------
            (StyleId::Neu, Surface::Panel) => {
                self.shadow(p, rect, r, Vec2::new(11.0, 11.0), 26.0, t.shadow);
                self.shadow(p, rect, r, Vec2::new(-8.0, -8.0), 20.0, t.shadow_hi);
                p.rect_filled(rect, r, t.panel);
                self.top_cap(p, rect, r, 0.5, alpha(t.panel_hi, 120));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 90));
            }
            (StyleId::Y2k, Surface::Panel) => {
                self.shadow(p, rect, r, Vec2::new(6.0, 6.0), 0.0, t.shadow);
                p.rect_filled(rect, r, rgb(186, 194, 204));
                self.top_cap(p, rect, r, 0.36, alpha(t.panel_hi, 205));
                // Chrome horizon: bright band over a dark band.
                let y0 = rect.min.y + rect.height() * 0.40;
                let y1 = rect.min.y + rect.height() * 0.50;
                let y2 = rect.min.y + rect.height() * 0.56;
                let inset = 2.0;
                if y1 > y0 {
                    p.rect_filled(
                        Rect::from_min_max(Pos2::new(rect.min.x + inset, y0), Pos2::new(rect.max.x - inset, y1)),
                        Rounding::ZERO,
                        alpha(Color32::WHITE, 130),
                    );
                }
                if y2 > y1 {
                    p.rect_filled(
                        Rect::from_min_max(Pos2::new(rect.min.x + inset, y1), Pos2::new(rect.max.x - inset, y2)),
                        Rounding::ZERO,
                        alpha(rgb(58, 70, 84), 70),
                    );
                }
                self.bottom_cap(p, rect, r, 0.4, alpha(t.panel_lo, 150));
                self.edge(p, rect, r, 0.5, 1.0, t.line_strong);
                self.edge(p, rect, r, 1.5, 1.0, alpha(Color32::WHITE, 170));
                self.brackets(p, rect.shrink(6.0), alpha(t.accent_deep, 190), 11.0, 1.6);
            }
            (StyleId::McBling, Surface::Panel) => {
                self.shadow(p, rect, r, Vec2::new(0.0, 9.0), 20.0, t.shadow);
                p.rect_filled(rect, r, t.panel);
                self.top_cap(p, rect, r, 0.46, alpha(Color32::WHITE, 175));
                self.bottom_cap(p, rect, r, 0.22, alpha(t.accent_soft, 130));
                self.edge(p, rect, r, 0.0, 2.5, t.accent);
                self.edge(p, rect, r, 5.0, 1.0, alpha(t.gold, 150));
            }
            (StyleId::Aero, Surface::Panel) => {
                self.shadow(p, rect, r, Vec2::new(0.0, 12.0), 28.0, t.shadow);
                p.rect_filled(rect, r, t.panel);
                self.top_cap(p, rect, r, 0.42, alpha(Color32::WHITE, 120));
                self.bottom_cap(p, rect, r, 0.28, alpha(t.bg_b, 30));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 205));
                // Aqua-style inner glow: a second white rim 3 px inside the glass edge.
                self.edge(p, rect, r, 3.0, 1.0, alpha(Color32::WHITE, 115));
                self.edge(p, rect, r, 2.2, 1.0, alpha(t.accent_deep, 30));
            }

            // ---------------- CARD ----------------
            (StyleId::Neu, Surface::Card) => {
                self.shadow(p, rect, r, Vec2::new(5.0, 5.0), 12.0, alpha(t.shadow.to_opaque(), 90));
                self.shadow(p, rect, r, Vec2::new(-4.0, -4.0), 10.0, alpha(Color32::WHITE, 215));
                p.rect_filled(rect, r, mix(t.panel, t.panel_hi, 0.55));
                self.top_cap(p, rect, r, 0.45, alpha(Color32::WHITE, 95));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 80));
            }
            (StyleId::Y2k, Surface::Card) => {
                self.shadow(p, rect, r, Vec2::new(3.0, 3.0), 0.0, alpha(t.shadow.to_opaque(), 150));
                p.rect_filled(rect, r, rgb(226, 230, 235));
                self.top_cap(p, rect, r, 0.48, alpha(Color32::WHITE, 210));
                self.bottom_cap(p, rect, r, 0.35, alpha(t.panel_lo, 120));
                self.edge(p, rect, r, 0.5, 1.0, t.line_strong);
                self.edge(p, rect, r, 1.5, 1.0, alpha(Color32::WHITE, 160));
            }
            (StyleId::McBling, Surface::Card) => {
                self.shadow(p, rect, r, Vec2::new(0.0, 5.0), 12.0, alpha(t.accent_deep.to_opaque(), 80));
                p.rect_filled(rect, r, rgb(255, 251, 253));
                self.top_cap(p, rect, r, 0.5, alpha(Color32::WHITE, 180));
                self.edge(p, rect, r, 0.0, 1.6, alpha(t.accent, 210));
            }
            (StyleId::Aero, Surface::Card) => {
                self.shadow(p, rect, r, Vec2::new(0.0, 8.0), 18.0, alpha(t.shadow.to_opaque(), 65));
                p.rect_filled(rect, r, alpha(Color32::WHITE, 186));
                self.top_cap(p, rect, r, 0.46, alpha(Color32::WHITE, 140));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 225));
                self.edge(p, rect, r, 2.5, 1.0, alpha(Color32::WHITE, 125));
            }

            // ---------------- WELL ----------------
            (StyleId::Neu, Surface::Well) => {
                p.rect_filled(rect, r, t.well);
                self.edge(p, rect, r, 0.5, 1.0, alpha(rgb(120, 130, 145), 55));
                self.edge(p, rect, r, 2.2, 1.0, alpha(Color32::WHITE, 90));
            }
            (StyleId::Y2k, Surface::Well) => {
                p.rect_filled(rect, r, t.well);
                self.top_cap(p, rect, r, 0.4, alpha(rgb(0, 0, 0), 120));
                self.scanlines(p, rect, alpha(t.accent_hi, 13));
                self.edge(p, rect, r, 0.5, 1.0, alpha(t.accent_hi, 70));
                self.edge(p, rect, r, 2.0, 1.0, alpha(t.accent_hi, 22));
            }
            (StyleId::McBling, Surface::Well) => {
                p.rect_filled(rect, r, t.well);
                self.edge(p, rect, r, 0.75, 1.6, alpha(t.accent, 140));
                self.edge(p, rect, r, 2.5, 1.0, alpha(Color32::WHITE, 150));
            }
            (StyleId::Aero, Surface::Well) => {
                p.rect_filled(rect, r, alpha(Color32::WHITE, 150));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 215));
                self.edge(p, rect, r, 2.2, 1.0, alpha(t.accent_deep, 34));
            }

            // ---------------- DARK ----------------
            (StyleId::Neu, Surface::Dark) => {
                self.shadow(p, rect, r, Vec2::new(9.0, 11.0), 26.0, alpha(t.shadow.to_opaque(), 150));
                p.rect_filled(rect, r, t.dark);
                self.top_cap(p, rect, r, 0.3, alpha(Color32::WHITE, 10));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 26));
            }
            (StyleId::Y2k, Surface::Dark) => {
                self.shadow(p, rect, r, Vec2::new(6.0, 6.0), 0.0, alpha(rgb(0, 0, 0), 170));
                p.rect_filled(rect, r, rgb(5, 9, 14));
                self.top_cap(p, rect, r, 0.36, alpha(rgb(28, 46, 62), 235));
                self.bottom_cap(p, rect, r, 0.3, alpha(rgb(2, 5, 8), 200));
                self.scanlines(p, rect, alpha(t.accent_hi, 11));
                self.edge(p, rect, r, 0.5, 1.0, alpha(t.accent_hi, 80));
                self.edge(p, rect, r, 1.5, 1.0, alpha(t.accent_hi, 26));
                self.brackets(p, rect.shrink(5.0), alpha(t.accent_hi, 220), 12.0, 1.8);
            }
            (StyleId::McBling, Surface::Dark) => {
                self.shadow(p, rect, r, Vec2::new(0.0, 7.0), 16.0, alpha(t.red.to_opaque(), 110));
                p.rect_filled(rect, r, t.dark);
                self.top_cap(p, rect, r, 0.32, rgb(30, 13, 19));
                self.edge(p, rect, r, 0.0, 2.2, t.red);
                self.edge(p, rect, r, 4.5, 1.0, alpha(t.accent_hi, 70));
            }
            (StyleId::Aero, Surface::Dark) => {
                self.shadow(p, rect, r, Vec2::new(0.0, 12.0), 26.0, alpha(t.shadow.to_opaque(), 105));
                p.rect_filled(rect, r, t.dark);
                self.top_cap(p, rect, r, 0.44, alpha(Color32::WHITE, 34));
                self.top_cap(p, rect, r, 0.2, alpha(Color32::WHITE, 26));
                self.bottom_cap(p, rect, r, 0.3, alpha(rgb(2, 28, 40), 90));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 115));
                self.edge(p, rect, r, 3.0, 1.0, alpha(Color32::WHITE, 55));
            }

            // ---------------- DARK WELL ----------------
            (StyleId::Neu, Surface::DarkWell) => {
                p.rect_filled(rect, r, t.dark_2);
                self.top_cap(p, rect, r, 0.36, alpha(rgb(0, 0, 0), 70));
                self.bottom_cap(p, rect, r, 0.25, alpha(Color32::WHITE, 9));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 18));
            }
            (StyleId::Y2k, Surface::DarkWell) => {
                p.rect_filled(rect, r, rgb(4, 8, 12));
                self.top_cap(p, rect, r, 0.34, alpha(rgb(0, 0, 0), 150));
                self.scanlines(p, rect, alpha(t.accent_hi, 12));
                self.edge(p, rect, r, 0.5, 1.0, alpha(t.accent_hi, 48));
            }
            (StyleId::McBling, Surface::DarkWell) => {
                p.rect_filled(rect, r, t.dark_2);
                self.top_cap(p, rect, r, 0.32, alpha(rgb(0, 0, 0), 90));
                self.edge(p, rect, r, 0.5, 1.0, alpha(t.red, 120));
            }
            (StyleId::Aero, Surface::DarkWell) => {
                p.rect_filled(rect, r, alpha(rgb(3, 30, 44), 155));
                self.top_cap(p, rect, r, 0.36, alpha(rgb(0, 12, 20), 70));
                self.bottom_cap(p, rect, r, 0.22, alpha(Color32::WHITE, 16));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 58));
            }

            // ---------------- CHIP ----------------
            (StyleId::Neu, Surface::Chip) => {
                self.shadow(p, rect, r, Vec2::new(3.0, 3.0), 7.0, alpha(t.shadow.to_opaque(), 80));
                self.shadow(p, rect, r, Vec2::new(-2.0, -2.0), 6.0, alpha(Color32::WHITE, 215));
                p.rect_filled(rect, r, mix(t.panel, t.panel_hi, 0.5));
                self.top_cap(p, rect, r, 0.45, alpha(Color32::WHITE, 90));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 80));
            }
            (StyleId::Y2k, Surface::Chip) => {
                self.shadow(p, rect, r, Vec2::new(2.0, 2.0), 0.0, alpha(rgb(0, 0, 0), 120));
                p.rect_filled(rect, r, rgb(232, 236, 240));
                self.top_cap(p, rect, r, 0.48, alpha(Color32::WHITE, 215));
                self.bottom_cap(p, rect, r, 0.4, alpha(t.panel_lo, 135));
                self.edge(p, rect, r, 0.5, 1.0, t.line_strong);
            }
            (StyleId::McBling, Surface::Chip) => {
                self.shadow(p, rect, r, Vec2::new(0.0, 3.0), 7.0, alpha(t.accent_deep.to_opaque(), 75));
                p.rect_filled(rect, r, rgb(255, 252, 254));
                self.top_cap(p, rect, r, 0.5, alpha(Color32::WHITE, 170));
                self.edge(p, rect, r, 0.5, 1.5, alpha(t.accent, 210));
            }
            (StyleId::Aero, Surface::Chip) => {
                self.shadow(p, rect, r, Vec2::new(0.0, 5.0), 12.0, alpha(t.shadow.to_opaque(), 62));
                p.rect_filled(rect, r, alpha(Color32::WHITE, 185));
                self.top_cap(p, rect, r, 0.52, alpha(Color32::WHITE, 150));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 230));
                self.edge(p, rect, r, 2.0, 1.0, alpha(Color32::WHITE, 115));
            }

            // ---------------- ACTIVE CHIP / NAV ----------------
            (StyleId::Neu, Surface::ChipOn) => {
                self.shadow(p, rect, r, Vec2::new(4.0, 5.0), 10.0, alpha(t.shadow.to_opaque(), 140));
                p.rect_filled(rect, r, t.dark);
                self.top_cap(p, rect, r, 0.42, alpha(Color32::WHITE, 16));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 22));
            }
            (StyleId::Y2k, Surface::ChipOn) => {
                p.rect_filled(rect, r, rgb(7, 12, 18));
                self.top_cap(p, rect, r, 0.45, alpha(t.accent_hi, 24));
                self.edge(p, rect, r, 0.5, 1.0, alpha(t.accent_hi, 190));
                // Acid underline.
                let bar = Rect::from_min_max(
                    Pos2::new(rect.min.x + 6.0, rect.max.y - 4.0),
                    Pos2::new(rect.max.x - 6.0, rect.max.y - 1.5),
                );
                p.rect_filled(bar, Rounding::ZERO, t.accent_hi);
            }
            (StyleId::McBling, Surface::ChipOn) => {
                self.shadow(p, rect, r, Vec2::new(0.0, 4.0), 9.0, alpha(t.red.to_opaque(), 110));
                p.rect_filled(rect, r, t.dark);
                self.top_cap(p, rect, r, 0.42, alpha(t.red, 45));
                self.edge(p, rect, r, 0.75, 1.8, t.red);
            }
            (StyleId::Aero, Surface::ChipOn) => {
                self.shadow(p, rect, r, Vec2::new(0.0, 5.0), 12.0, alpha(t.accent_deep.to_opaque(), 95));
                p.rect_filled(rect, r, t.accent_deep);
                self.top_cap(p, rect, r, 0.48, alpha(t.accent, 155));
                self.top_cap(p, rect, r, 0.16, alpha(Color32::WHITE, 90));
                self.bottom_cap(p, rect, r, 0.25, alpha(rgb(4, 44, 72), 90));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 160));
            }

            // ---------------- ACCENT PILL ----------------
            (StyleId::Neu, Surface::AccentPill) => {
                p.rect_filled(rect, r, t.accent);
                self.top_cap(p, rect, r, 0.46, alpha(Color32::WHITE, 34));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 25));
            }
            (StyleId::Y2k, Surface::AccentPill) => {
                // Ice cyan keeps acid lime for the one primary action on screen.
                p.rect_filled(rect, r, t.accent_hi);
                self.top_cap(p, rect, r, 0.46, alpha(Color32::WHITE, 130));
                self.bottom_cap(p, rect, r, 0.26, alpha(t.accent_deep, 110));
                self.edge(p, rect, r, 0.5, 1.0, alpha(rgb(4, 26, 40), 160));
            }
            (StyleId::McBling, Surface::AccentPill) => {
                // Deep pink base + bright pink gloss: white text passes WCAG AA (5.9:1).
                p.rect_filled(rect, r, t.accent_deep);
                self.top_cap(p, rect, r, 0.5, alpha(t.accent, 150));
                self.edge(p, rect, r, 0.5, 1.4, t.gold);
            }
            (StyleId::Aero, Surface::AccentPill) => {
                // Deep aqua base + bright cyan gloss: white text passes WCAG AA (5.9:1).
                p.rect_filled(rect, r, t.accent_deep);
                self.top_cap(p, rect, r, 0.5, alpha(t.accent, 170));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 150));
            }

            // ---------------- INSET BAR ----------------
            (StyleId::Neu, Surface::InsetBar) => {
                p.rect_filled(rect, r, t.well);
                self.top_cap(p, rect, r, 0.4, alpha(rgb(120, 130, 145), 22));
                self.edge(p, rect, r, 0.5, 1.0, alpha(rgb(120, 130, 145), 40));
                self.edge(p, rect, r, 2.0, 1.0, alpha(Color32::WHITE, 55));
            }
            (StyleId::Y2k, Surface::InsetBar) => {
                p.rect_filled(rect, r, rgb(12, 19, 27));
                self.edge(p, rect, r, 0.5, 1.0, alpha(t.accent_hi, 55));
            }
            (StyleId::McBling, Surface::InsetBar) => {
                p.rect_filled(rect, r, rgb(255, 240, 248));
                self.edge(p, rect, r, 0.75, 1.2, alpha(t.accent, 130));
            }
            (StyleId::Aero, Surface::InsetBar) => {
                p.rect_filled(rect, r, alpha(Color32::WHITE, 128));
                self.top_cap(p, rect, r, 0.4, alpha(t.accent_deep, 24));
                self.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 205));
            }
        }
    }

    /// Text color that sits on a dark tray.
    pub fn on_dark_muted(&self) -> Color32 {
        self.theme.on_dark_muted
    }
}

// ---------------------------------------------------------------------------
// Text helpers
// ---------------------------------------------------------------------------

/// Paints wrapped text in the current layout and returns its response.
pub fn text_block(ui: &mut Ui, font: FontId, color: Color32, text: &str, width: f32) -> Response {
    let galley = ui.painter().layout(text.to_owned(), font, color, width);
    let size = Vec2::new(width, galley.size().y);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().galley(rect.min, galley, color);
    resp
}

/// Width of a single-line string in the given font.
pub fn text_width(ui: &Ui, font: FontId, text: &str) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, Color32::WHITE)
        .size()
        .x
}

/// Paints a single line of text at the given alignment inside `rect`.
pub fn text_at(p: &Painter, rect: Rect, align: egui::Align2, text: &str, font: FontId, color: Color32) -> Rect {
    let galley = p.layout_no_wrap(text.to_owned(), font, color);
    let pos = align.align_size_within_rect(galley.size(), rect).min;
    let bounds = Rect::from_min_size(pos, galley.size());
    p.galley(pos, galley, color);
    bounds
}

/// Paints a shadowed "word-art" title used by McBling.
pub fn display_title(ui: &mut Ui, skin: &Skin, text: &str, size: f32, color: Color32, width: f32) -> Response {
    let font = skin.font(Role::Display, size);
    if skin.style == StyleId::McBling {
        // Offset shadow layer first, then the bright face.
        let rim_galley = ui.painter().layout(text.to_owned(), font.clone(), alpha(Color32::WHITE, 215), width);
        let shadow_galley = ui.painter().layout(text.to_owned(), font.clone(), alpha(skin.theme.red, 150), width);
        let h = shadow_galley.size().y + 2.0;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
        // White rim first, then the red offset shadow, then the bright face.
        ui.painter().galley(rect.min + Vec2::new(2.1, 2.1), rim_galley, Color32::TRANSPARENT);
        ui.painter().galley(rect.min + Vec2::new(1.5, 1.5), shadow_galley, Color32::TRANSPARENT);
        let face = ui.painter().layout(text.to_owned(), font, color, width);
        ui.painter().galley(rect.min, face, color);
        resp
    } else {
        text_block(ui, font, color, text, width)
    }
}

// ---------------------------------------------------------------------------
// Buttons and switches
// ---------------------------------------------------------------------------

pub fn button(
    ui: &mut Ui,
    skin: &Skin,
    label: &str,
    icon: Option<Icon>,
    kind: BtnKind,
    height: f32,
    font_size: f32,
) -> Response {
    let t = &skin.theme;
    let font = skin.font(Role::Semi, font_size);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, Color32::PLACEHOLDER);
    let icon_size = 15.0;
    let gap = if icon.is_some() { 7.0 } else { 0.0 };
    let pad_x = match kind {
        BtnKind::Ghost => 9.0,
        BtnKind::Chip | BtnKind::ChipOn => 13.0,
        _ => 15.0,
    };
    let w = galley.size().x + pad_x * 2.0 + if icon.is_some() { icon_size + gap } else { 0.0 };
    let h = height.max(galley.size().y + 10.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();

    let radius = match skin.style {
        StyleId::Y2k => 4.0,
        _ => h * 0.5,
    };

    // Primary fills use accent_deep on McBling and Aero so white text passes WCAG AA.
    let bg = match kind {
        BtnKind::Primary => match skin.style {
            StyleId::McBling | StyleId::Aero => t.accent_deep,
            _ => t.accent,
        },
        BtnKind::Dark => t.dark,
        BtnKind::Soft => mix(t.panel, t.panel_hi, 0.5),
        BtnKind::Ghost => Color32::TRANSPARENT,
        BtnKind::Chip => t.panel_hi,
        BtnKind::ChipOn => t.dark,
    };
    let fg = match kind {
        BtnKind::Primary => t.accent_on,
        BtnKind::Dark | BtnKind::ChipOn => t.on_dark,
        BtnKind::Soft => t.ink,
        BtnKind::Chip => t.ink_2,
        BtnKind::Ghost => t.accent_deep,
    };

    let p = ui.painter();
    let r = skin.round(radius);
    match kind {
        BtnKind::Primary => {
            let fill = if pressed {
                mix(bg, Color32::BLACK, 0.16)
            } else if hovered {
                mix(bg, Color32::WHITE, 0.12)
            } else {
                bg
            };
            match skin.style {
                StyleId::Neu => {
                    if pressed {
                        // Pressed = sunken into the clay.
                        p.rect_filled(rect, r, mix(bg, Color32::BLACK, 0.10));
                        skin.top_cap(p, rect, r, 0.5, alpha(rgb(60, 20, 5), 80));
                        skin.bottom_cap(p, rect, r, 0.28, alpha(rgb(255, 200, 170), 42));
                        skin.edge(p, rect, r, 0.5, 1.0, alpha(rgb(80, 26, 8), 95));
                    } else {
                        skin.shadow(p, rect, r, Vec2::new(4.0, 5.0), 10.0, alpha(t.accent_deep.to_opaque(), 120));
                        p.rect_filled(rect, r, fill);
                        skin.top_cap(p, rect, r, 0.46, alpha(Color32::WHITE, 38));
                        skin.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 30));
                    }
                }
                StyleId::Y2k => {
                    skin.shadow(p, rect, r, Vec2::new(3.0, 3.0), 0.0, alpha(rgb(0, 0, 0), 170));
                    p.rect_filled(rect, r, fill);
                    skin.top_cap(p, rect, r, 0.46, alpha(Color32::WHITE, if pressed { 60 } else { 100 }));
                    skin.edge(p, rect, r, 0.5, 1.0, alpha(rgb(0, 0, 0), 170));
                }
                StyleId::McBling => {
                    skin.shadow(
                        p,
                        rect,
                        r,
                        Vec2::new(0.0, if pressed { 2.0 } else { 4.0 }),
                        if pressed { 4.0 } else { 9.0 },
                        alpha(t.accent_deep.to_opaque(), 110),
                    );
                    p.rect_filled(rect, r, fill);
                    // Bright pink gloss over the deep pink base keeps white text readable.
                    skin.top_cap(p, rect, r, 0.5, alpha(t.accent, if pressed { 60 } else { 135 }));
                    skin.bottom_cap(p, rect, r, 0.24, alpha(rgb(80, 6, 40), 70));
                    skin.edge(p, rect, r, 0.5, 1.5, t.gold);
                }
                StyleId::Aero => {
                    skin.shadow(
                        p,
                        rect,
                        r,
                        Vec2::new(0.0, if pressed { 2.0 } else { 5.0 }),
                        if pressed { 5.0 } else { 12.0 },
                        alpha(rgb(6, 50, 80), 105),
                    );
                    p.rect_filled(rect, r, fill);
                    let gloss = if pressed { 70 } else if hovered { 175 } else { 140 };
                    skin.top_cap(p, rect, r, 0.5, alpha(t.accent, gloss));
                    skin.top_cap(p, rect, r, 0.18, alpha(Color32::WHITE, if pressed { 40 } else { 110 }));
                    if !pressed {
                        skin.bottom_cap(p, rect, r, 0.26, alpha(rgb(4, 44, 72), 95));
                        // Specular dot: the gel highlight.
                        let dot = Pos2::new(rect.min.x + h * 0.42, rect.min.y + h * 0.27);
                        p.circle_filled(dot, (h * 0.075).max(1.5), alpha(Color32::WHITE, 150));
                    }
                    skin.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 160));
                }
            }
        }
        BtnKind::Dark => {
            let fill = if pressed {
                mix(t.dark, Color32::BLACK, 0.2)
            } else if hovered {
                mix(t.dark, Color32::WHITE, 0.08)
            } else {
                t.dark
            };
            match skin.style {
                StyleId::Neu => {
                    if pressed {
                        p.rect_filled(rect, r, mix(t.dark, Color32::WHITE, 0.06));
                        skin.top_cap(p, rect, r, 0.5, alpha(rgb(0, 0, 0), 120));
                        skin.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 16));
                    } else {
                        skin.shadow(p, rect, r, Vec2::new(4.0, 5.0), 10.0, alpha(t.shadow.to_opaque(), 140));
                        p.rect_filled(rect, r, fill);
                        skin.top_cap(p, rect, r, 0.45, alpha(Color32::WHITE, 18));
                    }
                }
                StyleId::Y2k => {
                    skin.shadow(p, rect, r, Vec2::new(3.0, 3.0), 0.0, alpha(rgb(0, 0, 0), 150));
                    p.rect_filled(rect, r, rgb(7, 12, 18));
                    skin.top_cap(p, rect, r, 0.45, alpha(t.accent_hi, 26));
                    skin.edge(p, rect, r, 0.5, 1.0, alpha(t.accent_hi, 185));
                }
                StyleId::McBling => {
                    skin.shadow(p, rect, r, Vec2::new(0.0, 4.0), 9.0, alpha(t.red.to_opaque(), 100));
                    p.rect_filled(rect, r, fill);
                    skin.top_cap(p, rect, r, 0.45, alpha(t.red, 46));
                    skin.edge(p, rect, r, 0.75, 1.6, t.red);
                }
                StyleId::Aero => {
                    skin.shadow(p, rect, r, Vec2::new(0.0, 5.0), 12.0, alpha(t.shadow.to_opaque(), 90));
                    p.rect_filled(rect, r, t.dark);
                    skin.top_cap(p, rect, r, 0.48, alpha(Color32::WHITE, 38));
                    skin.edge(p, rect, r, 0.5, 1.0, alpha(Color32::WHITE, 115));
                }
            }
        }
        BtnKind::Soft | BtnKind::Chip => {
            if pressed {
                match skin.style {
                    StyleId::Neu => {
                        // Pressed = sunken well (raised/sunken contract).
                        p.rect_filled(rect, r, t.well);
                        skin.top_cap(p, rect, r, 0.5, alpha(rgb(120, 130, 145), 54));
                        skin.edge(p, rect, r, 0.5, 1.0, alpha(rgb(120, 130, 145), 60));
                        skin.edge(p, rect, r, 2.0, 1.0, alpha(Color32::WHITE, 60));
                    }
                    StyleId::Y2k => {
                        skin.surface(p, rect, radius, Surface::Chip);
                        p.rect_filled(rect, r, alpha(rgb(0, 0, 0), 34));
                    }
                    StyleId::McBling => {
                        skin.surface(p, rect, radius, Surface::Chip);
                        p.rect_filled(rect, r, alpha(t.accent_deep, 34));
                    }
                    StyleId::Aero => {
                        skin.surface(p, rect, radius, Surface::Chip);
                        p.rect_filled(rect, r, alpha(t.accent_deep, 36));
                    }
                }
            } else {
                skin.surface(p, rect, radius, Surface::Chip);
                if hovered {
                    let tint = match skin.style {
                        StyleId::Neu => alpha(Color32::WHITE, 42),
                        StyleId::Y2k => alpha(Color32::WHITE, 36),
                        StyleId::McBling => alpha(t.accent_soft, 70),
                        StyleId::Aero => alpha(Color32::WHITE, 60),
                    };
                    p.rect_filled(rect, r, tint);
                }
            }
        }
        BtnKind::Ghost => {
            if hovered || pressed {
                p.rect_filled(rect, r, alpha(t.accent, if pressed { 32 } else { 20 }));
            }
        }
        BtnKind::ChipOn => {
            skin.surface(p, rect, radius, Surface::ChipOn);
            if hovered {
                p.rect_filled(rect, r, alpha(Color32::WHITE, 14));
            }
            if pressed {
                p.rect_filled(rect, r, alpha(Color32::BLACK, 34));
            }
        }
    }

    let content_w = galley.size().x + if icon.is_some() { icon_size + gap } else { 0.0 };
    let start_x = rect.center().x - content_w * 0.5;
    let center_y = rect.center().y;
    if let Some(icon) = icon {
        let ir = Rect::from_center_size(
            Pos2::new(start_x + icon_size * 0.5, center_y),
            Vec2::splat(icon_size),
        );
        icons::paint(ui.painter(), icon, ir, fg, 1.7);
    }
    let text_x = start_x + if icon.is_some() { icon_size + gap } else { 0.0 };
    let text_pos = Pos2::new(text_x, center_y - galley.size().y * 0.5);
    ui.painter().galley(text_pos, galley, fg);

    // Y2K: a single specular sweep on hover. Static band when "Animate surfaces" is off.
    if skin.style == StyleId::Y2k && !matches!(kind, BtnKind::Ghost) {
        let travel = if skin.animate {
            ui.ctx().animate_bool_with_time(resp.id.with("sweep"), hovered, 0.16)
        } else if hovered {
            0.5
        } else {
            0.0
        };
        if travel > 0.001 {
            let hh = rect.height();
            let x = rect.min.x - hh + travel * (rect.width() + hh * 2.2);
            let bw = (hh * 0.38).max(5.0);
            let skew = hh * 0.55;
            let poly = vec![
                Pos2::new(x, rect.max.y),
                Pos2::new(x + bw, rect.max.y),
                Pos2::new(x + bw + skew, rect.min.y),
                Pos2::new(x + skew, rect.min.y),
            ];
            let cp = p.with_clip_rect(rect.intersect(p.clip_rect()));
            cp.add(egui::Shape::convex_polygon(poly, alpha(Color32::WHITE, 30), Stroke::NONE));
        }
    }
    if resp.has_focus() {
        focus_ring(p, rect, radius, skin.style, t.focus);
    }
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Paints a themed toggle switch. `ui` should have space in its layout.
pub fn switch(ui: &mut Ui, skin: &Skin, on: bool) -> Response {
    let t = &skin.theme;
    let size = Vec2::new(46.0, 26.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let anim = ui.ctx().animate_bool_with_time(resp.id.with("knob"), on, 0.14);
    let p = ui.painter();
    let track_r = match skin.style {
        StyleId::Y2k => Rounding::same(3.0),
        _ => Rounding::same(13.0),
    };

    match skin.style {
        StyleId::Neu => {
            p.rect_filled(rect, track_r, t.well);
            skin.top_cap(p, rect, track_r, 0.42, alpha(rgb(120, 130, 145), 36));
            skin.edge(p, rect, track_r, 0.5, 1.0, alpha(rgb(120, 130, 145), 60));
            if anim > 0.0 {
                p.rect_filled(
                    rect,
                    track_r,
                    alpha(t.accent, (anim * 255.0) as u8),
                );
                skin.top_cap(p, rect, track_r, 0.42, alpha(rgb(90, 26, 0), (anim * 46.0) as u8));
            }
            let x = rect.min.x + 3.0 + anim * 20.0;
            let knob = Rect::from_min_size(Pos2::new(x, rect.min.y + 3.0), Vec2::splat(20.0));
            skin.shadow(p, knob, Rounding::same(10.0), Vec2::new(1.5, 2.0), 4.0, alpha(rgb(40, 30, 25), (60.0 + 60.0 * anim) as u8));
            p.circle_filled(knob.center(), 10.0, Color32::WHITE);
            p.circle_stroke(knob.center(), 9.5, Stroke::new(1.0_f32, alpha(rgb(255, 255, 255), 180)));
        }
        StyleId::Y2k => {
            p.rect_filled(rect, track_r, rgb(5, 9, 13));
            skin.edge(p, rect, track_r, 0.5, 1.0, alpha(t.accent_hi, 110));
            if anim > 0.0 {
                p.rect_filled(rect, track_r, mix(rgb(5, 9, 13), t.accent, anim));
                skin.edge(p, rect, track_r, 0.5, 1.0, alpha(rgb(0, 0, 0), 160));
            }
            let x = rect.min.x + 3.0 + anim * 20.0;
            let knob = Rect::from_min_size(Pos2::new(x, rect.min.y + 3.0), Vec2::splat(20.0));
            p.rect_filled(knob, Rounding::same(2.0), mix(rgb(139, 233, 255), rgb(5, 17, 10), anim));
            skin.edge(p, knob, Rounding::same(2.0), 0.5, 1.2, alpha(rgb(0, 0, 0), 170));
        }
        StyleId::McBling => {
            p.rect_filled(rect, track_r, rgb(255, 246, 251));
            skin.edge(p, rect, track_r, 0.75, 1.6, alpha(t.accent, 200));
            if anim > 0.0 {
                p.rect_filled(rect, track_r, mix(rgb(255, 246, 251), t.accent, anim));
                skin.top_cap(p, rect, track_r, 0.45, alpha(Color32::WHITE, (anim * 80.0) as u8));
            }
            let x = rect.min.x + 3.0 + anim * 20.0;
            let knob = Rect::from_min_size(Pos2::new(x, rect.min.y + 3.0), Vec2::splat(20.0));
            skin.shadow(p, knob, Rounding::same(10.0), Vec2::new(1.0, 2.0), 4.0, alpha(t.accent_deep.to_opaque(), 100));
            p.circle_filled(knob.center(), 10.0, Color32::WHITE);
            p.circle_stroke(knob.center(), 9.5, Stroke::new(1.2_f32, t.gold));
        }
        StyleId::Aero => {
            p.rect_filled(rect, track_r, alpha(Color32::WHITE, 130));
            skin.top_cap(p, rect, track_r, 0.45, alpha(t.accent_deep, 34));
            skin.edge(p, rect, track_r, 0.5, 1.0, alpha(Color32::WHITE, 220));
            if anim > 0.0 {
                p.rect_filled(rect, track_r, mix(alpha(Color32::WHITE, 130), t.accent, anim));
                skin.top_cap(p, rect, track_r, 0.48, alpha(Color32::WHITE, (anim * 95.0) as u8));
                skin.edge(p, rect, track_r, 0.5, 1.0, alpha(Color32::WHITE, 150));
            }
            let x = rect.min.x + 3.0 + anim * 20.0;
            let knob = Rect::from_min_size(Pos2::new(x, rect.min.y + 3.0), Vec2::splat(20.0));
            skin.shadow(p, knob, Rounding::same(10.0), Vec2::new(0.0, 2.0), 4.0, alpha(t.accent_deep.to_opaque(), 90));
            p.circle_filled(knob.center(), 10.0, Color32::WHITE);
            p.circle_stroke(knob.center(), 9.5, Stroke::new(1.0_f32, alpha(Color32::WHITE, 230)));
        }
    }

    if resp.has_focus() {
        focus_ring(p, rect, track_r.nw, skin.style, t.focus);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Wrapped paragraph inside a horizontal row, constrained to `width`.
pub fn wrap_para(ui: &mut Ui, font: FontId, color: Color32, text: &str, width: f32) -> f32 {
    let resp = text_block(ui, font, color, text, width.max(40.0));
    resp.rect.height()
}

/// Inline rich text with multiple fonts and colors, wrapped to `width`.
pub fn rich_block(ui: &mut Ui, parts: &[(FontId, Color32, String)], width: f32) -> Response {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width;
    for (font, color, text) in parts {
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id: font.clone(),
                color: *color,
                ..Default::default()
            },
        );
    }
    let galley = ui.fonts(|f| f.layout_job(job));
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, galley.size().y), Sense::hover());
    ui.painter().galley(rect.min, galley, Color32::WHITE);
    resp
}

/// Soft radial glow built from stacked translucent circles.
pub fn soft_blob(p: &Painter, center: Pos2, radius: f32, color: Color32, layers: usize) {
    let layers = layers.max(2);
    for i in 0..layers {
        let t = i as f32 / (layers - 1) as f32;
        let r = radius * (1.0 - 0.78 * t);
        let a = ((color.a() as f32) * 0.115).round().clamp(1.0, 255.0) as u8;
        p.circle_filled(center, r, alpha(color, a));
    }
}

/// Paints a miniature app preview of a style, used in Settings and the sidebar style card.
/// Colour a list fade ends in, matched to the bottom of a `Surface::Panel` pane.
pub fn pane_fade_color(skin: &Skin) -> Color32 {
    match skin.style {
        StyleId::Y2k => rgb(171, 179, 190),
        StyleId::McBling => rgb(255, 227, 242),
        StyleId::Aero => rgb(170, 216, 235),
        StyleId::Neu => skin.theme.panel,
    }
}

/// Soft bottom fade for a scrolling list: the cut row blends into the pane fill below it.
pub fn list_fade(p: &Painter, x: f32, width: f32, bottom: f32, color: Color32) {
    const FADE_H: f32 = 48.0;
    for i in 0..16 {
        let k = (i as f32 + 1.0) / 16.0;
        let y0 = bottom - FADE_H + i as f32 * (FADE_H / 16.0);
        p.rect_filled(
            Rect::from_min_max(Pos2::new(x, y0), Pos2::new(x + width, y0 + FADE_H / 16.0 + 0.1)),
            Rounding::ZERO,
            alpha(color, (k * k * 252.0) as u8),
        );
    }
}

pub fn preview_art(p: &Painter, rect: Rect, style: StyleId, time: f64) {
    let p = p.with_clip_rect(rect.intersect(p.clip_rect()));
    let r = Rounding::same(10.0);
    let w = rect.width();
    let h = rect.height();
    let at = |x: f32, y: f32| Pos2::new(rect.min.x + x * w, rect.min.y + y * h);
    let mini = |x: f32, y: f32, ww: f32, hh: f32| Rect::from_min_max(at(x, y), at(x + ww, y + hh));

    match style {
        StyleId::Neu => {
            p.rect_filled(rect, r, rgb(223, 226, 231));
            soft_blob(&p, at(0.15, 0.1), w * 0.5, rgb(255, 255, 255), 10);
            soft_blob(&p, at(0.9, 0.9), w * 0.45, rgb(190, 226, 245), 10);
            // sidebar rail
            let rail = mini(0.03, 0.08, 0.14, 0.84);
            p.rect_filled(rail, Rounding::same(7.0), rgb(232, 234, 238));
            p.circle_filled(at(0.1, 0.2), h * 0.055, rgb(18, 19, 21));
            for i in 0..3 {
                p.rect_filled(mini(0.075, 0.36 + i as f32 * 0.11, 0.05, 0.045), Rounding::same(3.0), rgb(180, 186, 196));
            }
            // dark date widget
            let dark = mini(0.64, 0.14, 0.3, 0.6);
            p.add(Shadow { offset: Vec2::new(4.0, 5.0), blur: 10.0, spread: 0.0, color: rgba_shadow(150) }.as_shape(dark, Rounding::same(10.0)));
            p.rect_filled(dark, Rounding::same(10.0), rgb(18, 19, 21));
            let well = dark.shrink(5.0);
            p.rect_filled(well, Rounding::same(7.0), rgb(27, 29, 32));
            let day = p.layout_no_wrap("30".into(), fonts::font(style, Role::Display, h * 0.32), Color32::WHITE);
            p.galley(Pos2::new(well.min.x + 6.0, well.center().y - day.size().y * 0.5), day, Color32::WHITE);
            p.circle_filled(Pos2::new(dark.max.x - 12.0, dark.min.y + 11.0), 3.5, rgb(255, 122, 63));
            // orange pill + light card
            let pill = mini(0.23, 0.68, 0.16, 0.14);
            p.rect_filled(pill, Rounding::same(pill.height() * 0.5), rgb(200, 67, 26));
            let card = mini(0.22, 0.14, 0.36, 0.44);
            p.add(Shadow { offset: Vec2::new(4.0, 4.0), blur: 9.0, spread: 0.0, color: rgba_shadow(120) }.as_shape(card, Rounding::same(11.0)));
            p.rect_filled(card, Rounding::same(11.0), rgb(232, 234, 238));
            for i in 0..3 {
                p.rect_filled(mini(0.26, 0.2 + i as f32 * 0.1, 0.28 - i as f32 * 0.06, 0.045), Rounding::same(3.0), rgb(170, 176, 187));
            }
        }
        StyleId::Y2k => {
            p.rect_filled(rect, r, rgb(7, 11, 17));
            // metal ripple backdrop
            for i in 0..6 {
                let y = 0.12 + i as f32 * 0.14;
                let band = mini(0.0, y, 1.0, 0.035);
                let c = match i % 5 {
                    0 => rgb(214, 224, 234),
                    1 => rgb(70, 92, 112),
                    2 => rgb(139, 233, 255),
                    3 => rgb(36, 52, 68),
                    _ => rgb(182, 255, 46),
                };
                p.rect_filled(band, Rounding::ZERO, alpha(c, 70));
            }
            // HUD window
            let win = mini(0.2, 0.12, 0.56, 0.72);
            p.rect_filled(win.translate(Vec2::new(3.0, 3.0)), Rounding::same(3.0), alpha(Color32::BLACK, 140));
            p.rect_filled(win, Rounding::same(3.0), rgb(200, 207, 216));
            let cap = Rect::from_min_max(win.min, Pos2::new(win.max.x, win.min.y + win.height() * 0.46));
            p.rect_filled(cap, Rounding { nw: 3.0, ne: 3.0, sw: 0.0, se: 0.0 }, alpha(Color32::WHITE, 190));
            let band = Rect::from_min_max(at(0.2, 0.42), at(0.76, 0.48));
            p.rect_filled(band, Rounding::ZERO, alpha(rgb(60, 74, 88), 70));
            p.rect_stroke(win, Rounding::same(3.0), Stroke::new(1.0_f32, rgb(42, 54, 68)));
            // brackets
            let c = rgb(139, 233, 255);
            let s = Stroke::new(1.4_f32, c);
            let br = win.expand(4.0);
            for (corner, dx, dy) in [(br.left_top(), 1.0, 1.0), (br.right_top(), -1.0, 1.0), (br.left_bottom(), 1.0, -1.0), (br.right_bottom(), -1.0, -1.0)] {
                p.line_segment([corner, corner + Vec2::new(dx * 8.0, 0.0)], s);
                p.line_segment([corner, corner + Vec2::new(0.0, dy * 8.0)], s);
            }
            // acid pill and ice text bars
            let pill = mini(0.25, 0.6, 0.16, 0.13);
            p.rect_filled(pill, Rounding::same(2.0), rgb(182, 255, 46));
            p.rect_filled(mini(0.25, 0.22, 0.26, 0.05), Rounding::ZERO, rgb(8, 16, 25));
            p.rect_filled(mini(0.25, 0.31, 0.38, 0.04), Rounding::ZERO, rgb(56, 72, 88));
            p.rect_filled(mini(0.25, 0.38, 0.32, 0.04), Rounding::ZERO, rgb(56, 72, 88));
            let prompt = p.layout_no_wrap(">_".into(), fonts::font(style, Role::MonoBold, h * 0.15), rgb(139, 233, 255));
            p.galley(at(0.84, 0.3), prompt, Color32::WHITE);
        }
        StyleId::McBling => {
            p.rect_filled(rect, r, rgb(255, 217, 239));
            for gy in 0..3 {
                for gx in 0..8 {
                    let c = at(0.06 + gx as f32 * 0.125, 0.1 + gy as f32 * 0.3);
                    p.circle_filled(c, 1.6, alpha(Color32::WHITE, 170));
                }
            }
            soft_blob(&p, at(0.1, 0.2), w * 0.4, rgb(255, 255, 255), 8);
            // white card with pink border
            let card = mini(0.14, 0.16, 0.36, 0.6);
            p.add(Shadow { offset: Vec2::new(3.0, 4.0), blur: 8.0, spread: 0.0, color: rgba_shadow(100) }.as_shape(card, Rounding::same(10.0)));
            p.rect_filled(card, Rounding::same(10.0), rgb(255, 250, 253));
            p.rect_stroke(card, Rounding::same(10.0), Stroke::new(2.0_f32, rgb(255, 47, 143)));
            for i in 0..3 {
                p.rect_filled(mini(0.18, 0.24 + i as f32 * 0.11, 0.26 - i as f32 * 0.05, 0.05), Rounding::same(3.0), rgb(255, 143, 203));
            }
            // emo black card with blood-red border
            let dark = mini(0.55, 0.2, 0.32, 0.56);
            p.rect_filled(dark, Rounding::same(10.0), rgb(10, 7, 9));
            p.rect_stroke(dark, Rounding::same(10.0), Stroke::new(2.0_f32, rgb(224, 27, 47)));
            let face = p.layout_no_wrap("xoxo".into(), fonts::font(style, Role::Display, h * 0.2), rgb(255, 143, 203));
            p.galley(Pos2::new(dark.center().x - face.size().x * 0.5, dark.center().y - face.size().y * 0.5), face, Color32::WHITE);
            icons::paint(&p, Icon::Star, Rect::from_center_size(at(0.48, 0.14), Vec2::splat(h * 0.2)), rgb(255, 212, 71), 1.8);
            icons::paint(&p, Icon::Heart, Rect::from_center_size(at(0.9, 0.8), Vec2::splat(h * 0.17)), rgb(255, 47, 143), 1.8);
            let _ = time;
        }
        StyleId::Aero => {
            p.rect_filled(rect, r, rgb(96, 200, 236));
            soft_blob(&p, at(0.85, 0.1), w * 0.5, rgb(255, 255, 255), 12);
            soft_blob(&p, at(0.1, 0.95), w * 0.55, rgb(106, 209, 76), 12);
            soft_blob(&p, at(0.5, 0.5), w * 0.45, rgb(30, 160, 200), 10);
            // bubbles
            for (x, y, rr) in [(0.1, 0.24, 0.11_f32), (0.9, 0.72, 0.14), (0.38, 0.82, 0.08), (0.72, 0.18, 0.06)] {
                let c = at(x, y);
                let rad = h * rr;
                p.circle_stroke(c, rad, Stroke::new((rad * 0.22).max(1.2), alpha(Color32::WHITE, 190)));
                p.circle_filled(c - Vec2::new(rad * 0.32, rad * 0.34), rad * 0.24, alpha(Color32::WHITE, 220));
            }
            // glass date card
            let dark = mini(0.58, 0.14, 0.34, 0.64);
            p.add(Shadow { offset: Vec2::new(0.0, 5.0), blur: 12.0, spread: 0.0, color: rgba_shadow(95) }.as_shape(dark, Rounding::same(11.0)));
            p.rect_filled(dark, Rounding::same(11.0), alpha(rgb(8, 58, 78), 235));
            let cap = Rect::from_min_max(dark.min, Pos2::new(dark.max.x, dark.min.y + dark.height() * 0.44));
            p.rect_filled(cap, Rounding { nw: 11.0, ne: 11.0, sw: 0.0, se: 0.0 }, alpha(Color32::WHITE, 40));
            p.rect_stroke(dark, Rounding::same(11.0), Stroke::new(1.0_f32, alpha(Color32::WHITE, 130)));
            let day = p.layout_no_wrap("30".into(), fonts::font(style, Role::Display, h * 0.3), Color32::WHITE);
            p.galley(Pos2::new(dark.min.x + 12.0, dark.center().y - day.size().y * 0.5), day, Color32::WHITE);
            // glossy pill + light glass card
            let pill = mini(0.16, 0.66, 0.18, 0.16);
            p.rect_filled(pill, Rounding::same(pill.height() * 0.5), rgb(18, 143, 216));
            let ph = Rect::from_min_max(pill.min, Pos2::new(pill.max.x, pill.min.y + pill.height() * 0.5));
            p.rect_filled(ph, Rounding { nw: pill.height() * 0.5, ne: pill.height() * 0.5, sw: 0.0, se: 0.0 }, alpha(Color32::WHITE, 95));
            let card = mini(0.15, 0.16, 0.36, 0.42);
            p.rect_filled(card, Rounding::same(11.0), alpha(Color32::WHITE, 165));
            p.rect_stroke(card, Rounding::same(11.0), Stroke::new(1.0_f32, alpha(Color32::WHITE, 220)));
            for i in 0..3 {
                p.rect_filled(mini(0.19, 0.22 + i as f32 * 0.1, 0.27 - i as f32 * 0.06, 0.045), Rounding::same(3.0), alpha(rgb(10, 70, 95), 110));
            }
            let _ = time;
        }
    }
}

fn rgba_shadow(a: u8) -> Color32 {
    let f = |c: u8| (c as u32 * a as u32 / 255) as u8;
    Color32::from_rgba_premultiplied(f(20), f(30), f(45), a)
}
