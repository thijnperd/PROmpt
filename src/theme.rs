use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StyleId {
    Neu,
    Y2k,
    McBling,
    Aero,
}

impl Default for StyleId {
    fn default() -> Self {
        StyleId::Neu
    }
}

impl StyleId {
    pub const ALL: [StyleId; 4] = [StyleId::Neu, StyleId::Y2k, StyleId::McBling, StyleId::Aero];

    pub fn key(self) -> &'static str {
        match self {
            StyleId::Neu => "neu",
            StyleId::Y2k => "y2k",
            StyleId::McBling => "mcbling",
            StyleId::Aero => "aero",
        }
    }

    pub fn from_key(key: &str) -> Option<StyleId> {
        match key {
            "neu" | "neumorphism" => Some(StyleId::Neu),
            "y2k" => Some(StyleId::Y2k),
            "mcbling" | "bling" => Some(StyleId::McBling),
            "aero" => Some(StyleId::Aero),
            _ => None,
        }
    }

    pub fn meta(self) -> StyleMeta {
        match self {
            StyleId::Neu => StyleMeta {
                id: self,
                name: "Neumorphism",
                short: "Neu",
                era: "Soft UI · 2020s",
                blurb: "Soft clay surfaces, extruded trays, and the widget studies of Ibrahim Asiri.",
            },
            StyleId::Y2k => StyleMeta {
                id: self,
                name: "Y2K Futurism",
                short: "Y2K",
                era: "2000–2003",
                blurb: "Liquid chrome, gunmetal HUD windows, ice blue and acid green. Live metal shader.",
            },
            StyleId::McBling => StyleMeta {
                id: self,
                name: "McBling & DIY Social Web",
                short: "McBling",
                era: "2003–2007",
                blurb: "Hot pink, glitter, stickers, and a MySpace-era black and blood-red dark side.",
            },
            StyleId::Aero => StyleMeta {
                id: self,
                name: "Frutiger Aero",
                short: "Aero",
                era: "2007–2010",
                blurb: "Wet glass, bubbles, and glossy pills over an aqua-and-grass world. Live glass shader.",
            },
        }
    }

    /// True when this style paints a live procedural shader surface.
    pub fn has_shader(self) -> bool {
        matches!(self, StyleId::Y2k | StyleId::Aero)
    }

    pub fn hex_color(self) -> &'static str {
        match self {
            StyleId::Neu => "#dfe2e7",
            StyleId::Y2k => "#0d131a",
            StyleId::McBling => "#ffd9ef",
            StyleId::Aero => "#7fd2f0",
        }
    }

    pub fn next(self) -> StyleId {
        let all = Self::ALL;
        let idx = all.iter().position(|s| *s == self).unwrap_or(0);
        all[(idx + 1) % all.len()]
    }
}

pub struct StyleMeta {
    pub id: StyleId,
    pub name: &'static str,
    pub short: &'static str,
    pub era: &'static str,
    pub blurb: &'static str,
}

#[derive(Clone)]
pub struct Theme {
    pub style: StyleId,

    // window background
    pub bg: Color32,
    pub bg_a: Color32,
    pub bg_b: Color32,
    pub bg_c: Color32,

    // light surfaces
    pub panel: Color32,
    pub panel_hi: Color32,
    pub panel_lo: Color32,
    pub well: Color32,
    pub well_hi: Color32,

    // dark trays
    pub dark: Color32,
    pub dark_2: Color32,
    pub dark_3: Color32,
    pub on_dark: Color32,
    pub on_dark_body: Color32,
    pub on_dark_muted: Color32,

    // ink
    pub ink: Color32,
    pub ink_2: Color32,
    pub muted: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub dark_line: Color32,

    // accents
    pub accent: Color32,
    pub accent_on: Color32,
    pub accent_hi: Color32,
    pub accent_deep: Color32,
    pub accent_soft: Color32,
    pub sky: Color32,
    pub gold: Color32,
    pub red: Color32,
    pub good: Color32,
    pub good_hi: Color32,
    pub focus: Color32,

    // shadows
    pub shadow: Color32,
    pub shadow_hi: Color32,

    // geometry
    pub r_xl: f32,
    pub r_lg: f32,
    pub r_md: f32,
    pub r_sm: f32,
    pub r_ctl: f32,
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    // Premultiply in gamma space (CSS-like), matching paint::alpha.
    let f = |c: u8| (c as u32 * a as u32 / 255) as u8;
    Color32::from_rgba_premultiplied(f(r), f(g), f(b), a)
}

impl Theme {
    pub fn new(style: StyleId) -> Self {
        match style {
            StyleId::Neu => Self {
                style,
                bg: rgb(223, 226, 231),
                bg_a: rgb(248, 249, 251),
                bg_b: rgb(190, 226, 245),
                bg_c: rgb(236, 205, 192),
                panel: rgb(228, 231, 236),
                panel_hi: rgb(238, 240, 243),
                panel_lo: rgb(213, 217, 224),
                well: rgb(215, 219, 226),
                well_hi: rgb(238, 240, 243),
                dark: rgb(18, 19, 21),
                dark_2: rgb(27, 29, 32),
                dark_3: rgb(37, 40, 44),
                on_dark: rgb(245, 243, 239),
                on_dark_body: rgb(230, 227, 222),
                on_dark_muted: rgb(169, 171, 178),
                ink: rgb(20, 21, 24),
                ink_2: rgb(36, 38, 43),
                muted: rgb(84, 90, 100),
                line: rgba(20, 21, 24, 28),
                line_strong: rgba(20, 21, 24, 64),
                dark_line: rgba(255, 255, 255, 22),
                accent: rgb(200, 67, 26),
                accent_on: rgb(255, 255, 255),
                accent_hi: rgb(255, 122, 63),
                accent_deep: rgb(166, 52, 12),
                accent_soft: rgb(244, 214, 200),
                sky: rgb(166, 223, 250),
                gold: rgb(255, 214, 150),
                red: rgb(190, 52, 42),
                good: rgb(29, 122, 76),
                good_hi: rgb(127, 224, 169),
                focus: rgb(27, 95, 208),
                shadow: rgba(154, 161, 174, 120),
                shadow_hi: rgba(255, 255, 255, 235),
                r_xl: 26.0,
                r_lg: 20.0,
                r_md: 14.0,
                r_sm: 10.0,
                r_ctl: 999.0,
            },
            StyleId::Y2k => Self {
                style,
                bg: rgb(13, 19, 26),
                bg_a: rgb(8, 12, 18),
                bg_b: rgb(24, 36, 48),
                bg_c: rgb(28, 58, 74),
                panel: rgb(203, 210, 219),
                panel_hi: rgb(244, 246, 249),
                panel_lo: rgb(160, 169, 180),
                well: rgb(9, 14, 20),
                well_hi: rgb(19, 27, 37),
                dark: rgb(6, 10, 15),
                dark_2: rgb(11, 17, 25),
                dark_3: rgb(20, 30, 41),
                on_dark: rgb(232, 246, 255),
                on_dark_body: rgb(207, 227, 239),
                on_dark_muted: rgb(138, 163, 182),
                ink: rgb(8, 16, 25),
                ink_2: rgb(26, 40, 54),
                muted: rgb(56, 72, 88),
                line: rgba(8, 16, 25, 58),
                line_strong: rgb(42, 54, 68),
                dark_line: rgba(139, 233, 255, 55),
                accent: rgb(182, 255, 46),
                accent_on: rgb(5, 17, 10),
                accent_hi: rgb(139, 233, 255),
                accent_deep: rgb(11, 92, 134),
                accent_soft: rgb(201, 247, 255),
                sky: rgb(139, 233, 255),
                gold: rgb(182, 255, 46),
                red: rgb(255, 92, 92),
                good: rgb(29, 122, 76),
                good_hi: rgb(182, 255, 46),
                focus: rgb(47, 143, 255),
                shadow: rgba(4, 8, 13, 125),
                shadow_hi: rgba(255, 255, 255, 220),
                r_xl: 8.0,
                r_lg: 6.0,
                r_md: 5.0,
                r_sm: 4.0,
                r_ctl: 4.0,
            },
            StyleId::McBling => Self {
                style,
                bg: rgb(255, 217, 239),
                bg_a: rgb(255, 240, 248),
                bg_b: rgb(255, 179, 222),
                bg_c: rgb(255, 227, 110),
                panel: rgb(255, 247, 252),
                panel_hi: rgb(255, 255, 255),
                panel_lo: rgb(255, 214, 236),
                well: rgb(255, 240, 248),
                well_hi: rgb(255, 255, 255),
                dark: rgb(10, 7, 9),
                dark_2: rgb(19, 10, 14),
                dark_3: rgb(31, 16, 21),
                on_dark: rgb(255, 247, 234),
                on_dark_body: rgb(243, 233, 220),
                on_dark_muted: rgb(185, 163, 163),
                ink: rgb(33, 10, 23),
                ink_2: rgb(61, 16, 40),
                muted: rgb(109, 53, 83),
                line: rgba(61, 16, 40, 48),
                line_strong: rgba(255, 79, 176, 170),
                dark_line: rgba(224, 27, 47, 120),
                accent: rgb(255, 47, 143),
                accent_on: rgb(255, 255, 255),
                accent_hi: rgb(255, 143, 203),
                accent_deep: rgb(194, 18, 106),
                accent_soft: rgb(255, 208, 232),
                sky: rgb(159, 232, 255),
                gold: rgb(255, 212, 71),
                red: rgb(224, 27, 47),
                good: rgb(29, 122, 76),
                good_hi: rgb(125, 255, 176),
                focus: rgb(179, 18, 95),
                shadow: rgba(194, 18, 106, 90),
                shadow_hi: rgba(255, 255, 255, 235),
                r_xl: 24.0,
                r_lg: 18.0,
                r_md: 14.0,
                r_sm: 10.0,
                r_ctl: 999.0,
            },
            StyleId::Aero => Self {
                style,
                bg: rgb(127, 210, 240),
                bg_a: rgb(201, 241, 255),
                bg_b: rgb(47, 191, 224),
                bg_c: rgb(106, 209, 76),
                panel: rgba(255, 255, 255, 168),
                panel_hi: rgba(255, 255, 255, 224),
                panel_lo: rgba(219, 243, 255, 150),
                well: rgba(255, 255, 255, 118),
                well_hi: rgba(255, 255, 255, 170),
                dark: rgba(8, 58, 78, 236),
                dark_2: rgba(7, 44, 62, 226),
                dark_3: rgba(255, 255, 255, 38),
                on_dark: rgb(255, 255, 255),
                on_dark_body: rgb(232, 250, 255),
                on_dark_muted: rgb(189, 232, 244),
                ink: rgb(10, 51, 70),
                ink_2: rgb(20, 70, 92),
                muted: rgb(56, 98, 118),
                line: rgba(10, 70, 95, 56),
                line_strong: rgba(255, 255, 255, 225),
                dark_line: rgba(255, 255, 255, 60),
                accent: rgb(18, 143, 216),
                accent_on: rgb(255, 255, 255),
                accent_hi: rgb(159, 232, 255),
                accent_deep: rgb(10, 106, 158),
                accent_soft: rgb(214, 244, 255),
                sky: rgb(189, 238, 255),
                gold: rgb(87, 194, 53),
                red: rgb(214, 70, 60),
                good: rgb(34, 130, 44),
                good_hi: rgb(157, 255, 122),
                focus: rgb(10, 106, 158),
                shadow: rgba(6, 60, 90, 80),
                shadow_hi: rgba(255, 255, 255, 225),
                r_xl: 24.0,
                r_lg: 20.0,
                r_md: 15.0,
                r_sm: 11.0,
                r_ctl: 999.0,
            },
        }
    }
}
