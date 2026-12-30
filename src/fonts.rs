use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;

use crate::theme::StyleId;

#[derive(Clone, Copy, Debug)]
pub enum Role {
    Body,
    Semi,
    Bold,
    Display,
    Mono,
    MonoBold,
    Code,
}

/// Returns the font family name for a style and role.
pub fn family_name(style: StyleId, role: Role) -> &'static str {
    match (style, role) {
        (StyleId::Neu, Role::Body) => "neu-body",
        (StyleId::Neu, Role::Semi) => "neu-semi",
        (StyleId::Neu, Role::Bold) => "neu-bold",
        (StyleId::Neu, Role::Display) => "neu-display",
        (StyleId::Neu, Role::Mono) => "neu-mono",
        (StyleId::Neu, Role::MonoBold) => "neu-mono-bold",
        (StyleId::Neu, Role::Code) => "neu-mono",

        (StyleId::Y2k, Role::Body) => "y2k-body",
        (StyleId::Y2k, Role::Semi) => "y2k-semi",
        (StyleId::Y2k, Role::Bold) => "y2k-bold",
        (StyleId::Y2k, Role::Display) => "y2k-display",
        (StyleId::Y2k, Role::Mono) => "y2k-mono",
        (StyleId::Y2k, Role::MonoBold) => "y2k-mono-bold",
        (StyleId::Y2k, Role::Code) => "y2k-code",

        (StyleId::McBling, Role::Body) => "mc-body",
        (StyleId::McBling, Role::Semi) => "mc-semi",
        (StyleId::McBling, Role::Bold) => "mc-bold",
        (StyleId::McBling, Role::Display) => "mc-display",
        (StyleId::McBling, Role::Mono) => "mc-mono",
        (StyleId::McBling, Role::MonoBold) => "mc-mono-bold",
        (StyleId::McBling, Role::Code) => "mc-code",

        (StyleId::Aero, Role::Body) => "aero-body",
        (StyleId::Aero, Role::Semi) => "aero-semi",
        (StyleId::Aero, Role::Bold) => "aero-bold",
        (StyleId::Aero, Role::Display) => "aero-display",
        (StyleId::Aero, Role::Mono) => "aero-mono",
        (StyleId::Aero, Role::MonoBold) => "aero-mono-bold",
        (StyleId::Aero, Role::Code) => "aero-mono",
    }
}

pub fn family(style: StyleId, role: Role) -> FontFamily {
    FontFamily::Name(Arc::from(family_name(style, role)))
}

pub fn font(style: StyleId, role: Role, size: f32) -> FontId {
    FontId::new(size, family(style, role))
}

const MANROPE_400: &[u8] = include_bytes!("../assets/fonts/manrope-400.ttf");
const MANROPE_600: &[u8] = include_bytes!("../assets/fonts/manrope-600.ttf");
const MANROPE_800: &[u8] = include_bytes!("../assets/fonts/manrope-800.ttf");
const JETBRAINS_400: &[u8] = include_bytes!("../assets/fonts/jetbrains-mono-400.ttf");
const JETBRAINS_600: &[u8] = include_bytes!("../assets/fonts/jetbrains-mono-600.ttf");
const ORBITRON_700: &[u8] = include_bytes!("../assets/fonts/orbitron-700.ttf");
const ORBITRON_900: &[u8] = include_bytes!("../assets/fonts/orbitron-900.ttf");
const CHAKRA_400: &[u8] = include_bytes!("../assets/fonts/chakra-petch-400.ttf");
const CHAKRA_500: &[u8] = include_bytes!("../assets/fonts/chakra-petch-500.ttf");
const CHAKRA_700: &[u8] = include_bytes!("../assets/fonts/chakra-petch-700.ttf");
const SILKSCREEN_400: &[u8] = include_bytes!("../assets/fonts/silkscreen-400.ttf");
const SILKSCREEN_700: &[u8] = include_bytes!("../assets/fonts/silkscreen-700.ttf");
const PACIFICO_400: &[u8] = include_bytes!("../assets/fonts/pacifico-400.ttf");
const COMIC_400: &[u8] = include_bytes!("../assets/fonts/comic-neue-400.ttf");
const COMIC_700: &[u8] = include_bytes!("../assets/fonts/comic-neue-700.ttf");
const FREDOKA_600: &[u8] = include_bytes!("../assets/fonts/fredoka-600.ttf");
const FREDOKA_700: &[u8] = include_bytes!("../assets/fonts/fredoka-700.ttf");
const NUNITO_400: &[u8] = include_bytes!("../assets/fonts/nunito-sans-400.ttf");
const NUNITO_700: &[u8] = include_bytes!("../assets/fonts/nunito-sans-700.ttf");
const NUNITO_800: &[u8] = include_bytes!("../assets/fonts/nunito-sans-800.ttf");

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let faces: [(&str, &'static [u8]); 22] = [
        ("Manrope 400", MANROPE_400),
        ("Manrope 600", MANROPE_600),
        ("Manrope 800", MANROPE_800),
        ("JetBrains Mono 400", JETBRAINS_400),
        ("JetBrains Mono 600", JETBRAINS_600),
        ("Orbitron 700", ORBITRON_700),
        ("Orbitron 900", ORBITRON_900),
        ("Chakra Petch 400", CHAKRA_400),
        ("Chakra Petch 500", CHAKRA_500),
        ("Chakra Petch 700", CHAKRA_700),
        ("Silkscreen 400", SILKSCREEN_400),
        ("Silkscreen 700", SILKSCREEN_700),
        ("Pacifico 400", PACIFICO_400),
        ("Comic Neue 400", COMIC_400),
        ("Comic Neue 700", COMIC_700),
        ("Fredoka 600", FREDOKA_600),
        ("Fredoka 700", FREDOKA_700),
        ("Nunito Sans 400", NUNITO_400),
        ("Nunito Sans 700", NUNITO_700),
        ("Nunito Sans 800", NUNITO_800),
        ("_unused_a", MANROPE_400),
        ("_unused_b", MANROPE_400),
    ];
    for (name, bytes) in faces {
        if name.starts_with('_') {
            continue;
        }
        fonts.font_data.insert(name.to_owned(), FontData::from_static(bytes));
    }

    // Fallbacks kept from egui's default fonts (emoji and symbols).
    let mut fallback: Vec<String> = Vec::new();
    for name in ["NotoEmoji-Regular", "emoji-icon-font", "Ubuntu-Light", "Hack"] {
        if fonts.font_data.contains_key(name) {
            fallback.push(name.to_owned());
        }
    }

    let defs: [(&str, &[&str]); 28] = [
        ("neu-body", &["Manrope 400"]),
        ("neu-semi", &["Manrope 600"]),
        ("neu-bold", &["Manrope 800"]),
        ("neu-display", &["Manrope 800"]),
        ("neu-mono", &["JetBrains Mono 400"]),
        ("neu-mono-bold", &["JetBrains Mono 600"]),
        ("y2k-body", &["Chakra Petch 400"]),
        ("y2k-semi", &["Chakra Petch 500"]),
        ("y2k-bold", &["Chakra Petch 700"]),
        ("y2k-display", &["Orbitron 900", "Chakra Petch 700"]),
        ("y2k-mono", &["Silkscreen 400", "JetBrains Mono 400"]),
        ("y2k-mono-bold", &["Silkscreen 700", "JetBrains Mono 600"]),
        ("y2k-code", &["JetBrains Mono 400"]),
        ("mc-body", &["Comic Neue 400"]),
        ("mc-semi", &["Comic Neue 700"]),
        ("mc-bold", &["Comic Neue 700"]),
        ("mc-display", &["Pacifico 400", "Comic Neue 700"]),
        ("mc-mono", &["Silkscreen 400", "JetBrains Mono 400"]),
        ("mc-mono-bold", &["Silkscreen 700", "JetBrains Mono 600"]),
        ("mc-code", &["JetBrains Mono 400"]),
        ("aero-body", &["Nunito Sans 400"]),
        ("aero-semi", &["Nunito Sans 700"]),
        ("aero-bold", &["Nunito Sans 800"]),
        ("aero-display", &["Fredoka 700", "Nunito Sans 800"]),
        ("aero-mono", &["JetBrains Mono 400"]),
        ("aero-mono-bold", &["JetBrains Mono 600"]),
        ("aero-code", &["JetBrains Mono 400"]),
        ("aero-display-soft", &["Fredoka 600", "Nunito Sans 700"]),
    ];

    for (family, names) in defs {
        let mut list: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
        list.extend(fallback.iter().cloned());
        fonts.families.insert(FontFamily::Name(Arc::from(family)), list);
    }

    ctx.set_fonts(fonts);
}
