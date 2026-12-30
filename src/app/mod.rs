mod forge;
mod library;
mod settings;
mod sources;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chrono::{Local, NaiveDate};
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, Id, Layout, Pos2, Rect, Rounding, Sense, Stroke, Ui,
    UiBuilder, Vec2, ViewportCommand,
};
use serde::{Deserialize, Serialize};

use crate::compiler::{self, ForgedPrompt};
use crate::data::{self, CustomDirective, Data, Toggles};
use crate::fonts::Role;
use crate::icons::{self, Icon};
use crate::paint::{self, alpha, rgb, BtnKind, Skin, Surface};
use crate::shader::{self, ShaderCache, ShaderKind};
use crate::theme::{StyleId, Theme};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Forge,
    Library,
    Sources,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LibTab {
    Habits,
    Templates,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SrcTab {
    Findings,
    Library,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Persisted {
    #[serde(default)]
    raw: Option<String>,
    #[serde(default)]
    toggles: Option<Toggles>,
    #[serde(default)]
    directives: Option<Vec<CustomDirective>>,
    #[serde(default)]
    style: Option<StyleId>,
    #[serde(default)]
    animate: Option<bool>,
}

#[derive(Clone)]
pub struct ShotSpec {
    pub style: StyleId,
    pub view: View,
    pub settings: bool,
    pub name: String,
}

struct ShotState {
    dir: PathBuf,
    specs: Vec<ShotSpec>,
    index: usize,
    frames: u32,
    applied: bool,
    requested: bool,
}

#[derive(Clone, Default)]
pub struct AppOptions {
    pub width: f32,
    pub height: f32,
    pub shot_dir: Option<PathBuf>,
    pub style: Option<StyleId>,
    pub view: Option<String>,
}

pub struct App {
    db: &'static Data,
    // Persisted state
    raw: String,
    toggles: Toggles,
    directives: Vec<CustomDirective>,
    style: StyleId,
    animate: bool,
    theme: Theme,
    // Derived state
    forged: Option<ForgedPrompt>,
    issue: Option<String>,
    preset_id: String,
    today: NaiveDate,
    // UI state
    view: View,
    lib_tab: LibTab,
    lib_query: String,
    lib_category: String,
    src_tab: SrcTab,
    src_query: String,
    src_category: String,
    settings_open: bool,
    show_upgrades: bool,
    copy_flash_until: f64,
    toast: Option<(String, f64)>,
    time: f64,
    dirty: bool,
    last_dirty_at: f64,
    // Rendering
    shader: Arc<ShaderCache>,
    applied_style: Option<StyleId>,
    last_title_view: Option<View>,
    // Screenshot harness
    shot: Option<ShotState>,
}

fn state_path() -> Option<PathBuf> {
    if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("PROmpt").join("state.json"))
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME")
            .map(|dir| PathBuf::from(dir).join("Library/Application Support/PROmpt/state.json"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|dir| PathBuf::from(dir).join(".config")))
            .map(|dir| dir.join("prompt").join("state.json"))
    }
}

fn downloads_path(filename: &str) -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    if let Some(home) = home {
        let dl = home.join("Downloads");
        if dl.is_dir() {
            return dl.join(filename);
        }
        return home.join(filename);
    }
    PathBuf::from(filename)
}

fn clean_directives(list: Vec<CustomDirective>) -> Vec<CustomDirective> {
    list.into_iter()
        .filter(|d| !d.id.is_empty() && !d.snippet.trim().is_empty())
        .collect()
}

/// Every style x page combination for the screenshot mode.
pub fn shot_specs() -> Vec<ShotSpec> {
    let pages: [(&str, View, bool); 4] = [
        ("forge", View::Forge, false),
        ("library", View::Library, false),
        ("sources", View::Sources, false),
        ("settings", View::Forge, true),
    ];
    let filter = std::env::var("PROMPT_SHOT").unwrap_or_default();
    let mut specs = Vec::new();
    for style in StyleId::ALL {
        for (page, view, settings) in pages {
            let name = format!("{}-{}.png", style.key(), page);
            if !filter.is_empty() && !filter.split(',').any(|part| name.starts_with(part.trim())) {
                continue;
            }
            specs.push(ShotSpec {
                style,
                view,
                settings,
                name,
            });
        }
    }
    specs
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, options: AppOptions) -> Self {
        crate::fonts::install(&cc.egui_ctx);
        let db = data::data();
        let stored: Persisted = state_path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();

        let style = options
            .style
            .or(stored.style)
            .unwrap_or(StyleId::Neu);
        let theme = Theme::new(style);
        let raw = stored.raw.unwrap_or_else(|| db.initial_prompt.clone());
        let toggles = stored
            .toggles
            .unwrap_or_else(|| db.default_toggles.clone())
            .normalize();
        let directives = clean_directives(stored.directives.unwrap_or_default());
        let animate = stored.animate.unwrap_or(true);
        let today = Local::now().date_naive();

        let view = match options.view.as_deref() {
            Some("library") => View::Library,
            Some("sources") => View::Sources,
            Some("forge") | Some("settings") => View::Forge,
            _ => View::Forge,
        };
        let settings_open = options.view.as_deref() == Some("settings");
        let shot = options.shot_dir.map(|dir| ShotState {
            dir,
            specs: shot_specs(),
            index: 0,
            frames: 0,
            applied: false,
            requested: false,
        });

        Self {
            db,
            raw,
            toggles,
            directives,
            style,
            animate,
            theme,
            forged: None,
            issue: None,
            preset_id: db.find_preset_id(&db.default_toggles),
            today,
            view,
            lib_tab: LibTab::Habits,
            lib_query: String::new(),
            lib_category: "All".into(),
            src_tab: SrcTab::Findings,
            src_query: String::new(),
            src_category: "All".into(),
            settings_open,
            show_upgrades: false,
            copy_flash_until: 0.0,
            toast: None,
            time: 0.0,
            dirty: false,
            last_dirty_at: 0.0,
            shader: ShaderCache::new(),
            applied_style: None,
            last_title_view: None,
            shot,
        }
    }

    pub fn skin(&self) -> Skin {
        Skin::new(&self.theme, self.time, self.animate)
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.last_dirty_at = self.time;
    }

    fn set_style(&mut self, style: StyleId) {
        if self.style != style {
            self.style = style;
            self.theme = Theme::new(style);
            self.applied_style = None;
            self.mark_dirty();
        }
    }

    fn toast(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), self.time + 3.2));
    }

    fn save_state(&mut self) {
        let Some(path) = state_path() else {
            self.dirty = false;
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let state = Persisted {
            raw: Some(self.raw.clone()),
            toggles: Some(self.toggles.clone()),
            directives: Some(self.directives.clone()),
            style: Some(self.style),
            animate: Some(self.animate),
        };
        if let Ok(text) = serde_json::to_string_pretty(&state) {
            let _ = std::fs::write(path, text);
        }
        self.dirty = false;
    }

    fn autosave(&mut self) {
        if self.dirty && self.time - self.last_dirty_at > 0.6 {
            self.save_state();
        }
    }

    fn apply_style_visuals(&mut self, ctx: &egui::Context) {
        if self.applied_style == Some(self.style) {
            return;
        }
        let t = &self.theme;
        let mut visuals = if self.style == StyleId::Y2k {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.window_fill = t.dark;
        visuals.window_stroke = Stroke::NONE;
        visuals.extreme_bg_color = Color32::TRANSPARENT;
        visuals.faint_bg_color = Color32::TRANSPARENT;
        visuals.selection.bg_fill = alpha(t.accent, 90);
        visuals.selection.stroke = Stroke::new(1.0_f32, t.on_dark);
        visuals.text_cursor.stroke = Stroke::new(1.5_f32, t.accent);
        visuals.hyperlink_color = t.accent_deep;
        // The scroll bar handle uses the widget fg stroke; tint it with the style accent
        // so the bar reads on light panels, dark trays, and glass.
        let bar_color = match self.style {
            StyleId::Y2k => rgb(62, 138, 170),
            StyleId::Aero => rgb(14, 112, 164),
            _ => t.accent_deep,
        };
        let bar_stroke = Stroke::new(1.0_f32, bar_color);
        visuals.widgets.inactive.fg_stroke = bar_stroke;
        visuals.widgets.hovered.fg_stroke = bar_stroke;
        visuals.widgets.active.fg_stroke = bar_stroke;
        visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
        visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        visuals.widgets.hovered.bg_stroke = Stroke::NONE;
        visuals.widgets.active.bg_stroke = Stroke::NONE;
        if self.style == StyleId::Y2k {
            visuals.override_text_color = Some(t.on_dark_body);
        } else {
            visuals.override_text_color = Some(t.ink);
        }
        ctx.set_visuals(visuals);
        ctx.style_mut(|style| {
            use egui::{FontId, TextStyle};
            style.text_styles.insert(TextStyle::Body, FontId::new(13.0, crate::fonts::family(self.style, Role::Body)));
            style.text_styles.insert(TextStyle::Button, FontId::new(12.0, crate::fonts::family(self.style, Role::Semi)));
            style.text_styles.insert(TextStyle::Small, FontId::new(10.5, crate::fonts::family(self.style, Role::Body)));
            style.text_styles.insert(TextStyle::Monospace, FontId::new(11.0, crate::fonts::family(self.style, Role::Code)));
            style.text_styles.insert(TextStyle::Heading, FontId::new(20.0, crate::fonts::family(self.style, Role::Display)));
            // Scroll bars: always drawn when content scrolls, with a visible resting handle.
            let sc = &mut style.spacing.scroll;
            sc.floating = true;
            sc.foreground_color = true;
            sc.bar_width = 8.0;
            sc.floating_width = 5.0;
            sc.floating_allocated_width = 12.0;
            sc.dormant_background_opacity = 0.0;
            sc.dormant_handle_opacity = 0.8;
            sc.active_background_opacity = 0.12;
            sc.active_handle_opacity = 0.92;
            sc.interact_background_opacity = 0.25;
            sc.interact_handle_opacity = 1.0;
            style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        });
        self.applied_style = Some(self.style);
    }

    // ------------------------------------------------------------------
    // Screenshot harness
    // ------------------------------------------------------------------

    fn shot_pre(&mut self, ctx: &egui::Context) {
        let Some((index, applied)) = self.shot.as_ref().map(|shot| (shot.index, shot.applied)) else {
            return;
        };
        if !applied {
            let spec = self.shot.as_ref().map(|shot| shot.specs[index].clone()).unwrap();
            self.set_style(spec.style);
            self.view = spec.view;
            self.settings_open = spec.settings;
            self.show_upgrades = false;
            self.applied_style = None;
            if let Some(shot) = self.shot.as_mut() {
                shot.applied = true;
                shot.frames = 0;
            }
        }
        ctx.request_repaint();
        if let Some(shot) = self.shot.as_mut() {
            shot.frames += 1;
            if shot.frames > 14 && !shot.requested {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot);
                shot.requested = true;
            }
        }
    }

    fn shot_post(&mut self, ctx: &egui::Context) {
        if self.shot.is_none() {
            return;
        }
        let image = ctx.input(|input| {
            input.events.iter().find_map(|event| {
                if let egui::Event::Screenshot { image, .. } = event {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });
        let Some(image) = image else { return };
        let Some(shot) = self.shot.as_mut() else { return };
        if !shot.requested {
            return;
        }
        let spec = shot.specs[shot.index].clone();
        let _ = std::fs::create_dir_all(&shot.dir);
        let path = shot.dir.join(&spec.name);
        let [w, h] = image.size;
        let mut bytes = Vec::with_capacity(w * h * 4);
        for pixel in &image.pixels {
            bytes.extend_from_slice(&pixel.to_array());
        }
        let result = image::save_buffer(&path, &bytes, w as u32, h as u32, image::ExtendedColorType::Rgba8);
        eprintln!("PROmpt shot {} -> {} ({:?})", spec.name, path.display(), result);
        shot.index += 1;
        shot.frames = 0;
        shot.requested = false;
        shot.applied = false;
        if shot.index >= shot.specs.len() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            self.shot = None;
        }
    }

    // ------------------------------------------------------------------
    // Frame
    // ------------------------------------------------------------------

    fn update_inner(&mut self, ctx: &egui::Context) {
        self.time = ctx.input(|input| input.time);
        self.today = Local::now().date_naive();
        self.forged = compiler::forge_prompt(&self.raw, &self.toggles, &self.directives, self.today);
        self.issue = compiler::get_input_issue(&self.raw);
        self.preset_id = self.db.find_preset_id(&self.toggles);
        self.apply_style_visuals(ctx);

        if self.shot.is_some() {
            self.shot_pre(ctx);
        }

        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) && self.settings_open {
            self.settings_open = false;
        }

        let wanted_title = match self.view {
            View::Forge => "PROmpt",
            View::Library => "PROmpt — Mega Library",
            View::Sources => "PROmpt — Sources",
        };
        if self.last_title_view != Some(self.view) {
            ctx.send_viewport_cmd(ViewportCommand::Title(wanted_title.to_string()));
            self.last_title_view = Some(self.view);
        }

        self.backdrop(ctx);
        self.header(ctx);
        self.sidebar(ctx);
        self.statusbar(ctx);
        self.workspace(ctx);

        if self.settings_open {
            self.settings_modal(ctx);
        }
        self.toast_overlay(ctx);

        if self.shot.is_none() {
            if self.style.has_shader() && self.animate {
                ctx.request_repaint();
            } else if self.style == StyleId::McBling && self.animate {
                // Sparkles twinkle on a slow tick, so no 60 fps repaint is needed.
                ctx.request_repaint_after(Duration::from_millis(60));
            }
        }
        if self.toast.is_some() {
            ctx.request_repaint_after(Duration::from_millis(120));
        }
        if let Some((_, until)) = &self.toast {
            if self.time > *until {
                self.toast = None;
            }
        }
        if self.copy_flash_until > 0.0 && self.time > self.copy_flash_until {
            self.copy_flash_until = 0.0;
        }
        self.autosave();
        if self.shot.is_some() {
            self.shot_post(ctx);
        }
    }

    // ------------------------------------------------------------------
    // Backdrop (painted on the background layer, behind every panel)
    // ------------------------------------------------------------------

    fn backdrop(&self, ctx: &egui::Context) {
        let skin = self.skin();
        let t = &skin.theme;
        let full = ctx.screen_rect();
        let p = ctx.layer_painter(egui::LayerId::background());
        match self.style {
            StyleId::Neu => {
                p.rect_filled(full, Rounding::ZERO, t.bg);
                paint::soft_blob(&p, Pos2::new(full.min.x + full.width() * 0.05, full.min.y - full.height() * 0.05), full.width() * 0.5, alpha(rgb(255, 255, 255), 235), 16);
                paint::soft_blob(&p, Pos2::new(full.max.x - full.width() * 0.02, full.min.y + full.height() * 0.1), full.width() * 0.4, alpha(rgb(166, 223, 250), 190), 14);
                paint::soft_blob(&p, Pos2::new(full.center().x + full.width() * 0.1, full.max.y + full.height() * 0.08), full.width() * 0.45, alpha(rgb(226, 110, 70), 105), 14);
            }
            StyleId::Y2k => {
                p.rect_filled(full, Rounding::ZERO, t.bg);
                shader::paint(&p, &self.shader, full, ShaderKind::Metal, self.time, self.animate);
            }
            StyleId::McBling => {
                p.rect_filled(full, Rounding::ZERO, rgb(255, 217, 239));
                paint::soft_blob(&p, Pos2::new(full.min.x + full.width() * 0.08, full.min.y + full.height() * 0.05), full.width() * 0.5, alpha(rgb(255, 255, 255), 200), 14);
                paint::soft_blob(&p, Pos2::new(full.max.x - 20.0, full.max.y + full.height() * 0.05), full.width() * 0.45, alpha(rgb(255, 227, 110), 190), 14);
                paint::soft_blob(&p, Pos2::new(full.min.x + full.width() * 0.55, full.max.y), full.width() * 0.4, alpha(rgb(255, 120, 190), 150), 12);
                bling_dots(&p, full, rgb(255, 79, 176), 30.0, 0.42);
            }
            StyleId::Aero => {
                p.rect_filled(full, Rounding::ZERO, rgb(96, 200, 236));
                shader::paint(&p, &self.shader, full, ShaderKind::Glass, self.time, self.animate);
            }
        }
    }

    // ------------------------------------------------------------------
    // Header
    // ------------------------------------------------------------------

    fn header(&mut self, ctx: &egui::Context) {
        let skin = self.skin();
        egui::TopBottomPanel::top("app_header")
            .exact_height(58.0)
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let p = ui.painter().clone();
                let t = &skin.theme;
                match skin.style {
                    StyleId::Neu => {
                        p.rect_filled(rect, Rounding::ZERO, alpha(t.bg, 242));
                        p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, alpha(Color32::WHITE, 190)));
                    }
                    StyleId::Y2k => {
                        p.rect_filled(rect, Rounding::ZERO, rgb(183, 190, 199));
                        skin.top_cap(&p, rect, Rounding::ZERO, 0.5, alpha(t.panel_hi, 210));
                        p.rect_filled(
                            Rect::from_min_max(Pos2::new(rect.min.x, rect.max.y - 7.0), rect.max),
                            Rounding::ZERO,
                            alpha(t.panel_lo, 190),
                        );
                        p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, alpha(t.accent_hi, 150)));
                    }
                    StyleId::McBling => {
                        p.rect_filled(rect, Rounding::ZERO, rgb(255, 238, 248));
                        skin.top_cap(&p, rect, Rounding::ZERO, 0.55, alpha(Color32::WHITE, 150));
                        bling_dots(&p, rect, t.accent, 34.0, 0.55);
                        p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(2.0_f32, alpha(t.accent, 175)));
                    }
                    StyleId::Aero => {
                        p.rect_filled(rect, Rounding::ZERO, alpha(Color32::WHITE, 128));
                        skin.top_cap(&p, rect, Rounding::ZERO, 0.55, alpha(Color32::WHITE, 120));
                        p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0_f32, alpha(Color32::WHITE, 215)));
                    }
                }

                let (title, sub) = match self.view {
                    View::Forge => ("Forge", "Compile a rough ask into a dated, precise brief."),
                    View::Library => ("Mega Library", "Field-tested habits and ready-to-adapt templates."),
                    View::Sources => ("Sources", "The primary sources behind every rule."),
                };
                let title_color = match skin.style {
                    StyleId::Y2k => t.ink,
                    StyleId::McBling => t.accent_deep,
                    _ => t.ink,
                };
                let sub_color = match skin.style {
                    StyleId::Y2k => t.ink_2,
                    _ => t.muted,
                };
                // McBling's script face has tall ascenders, so it sits lower in the header.
                let (title_dy, sub_dy) = if skin.style == StyleId::McBling { (12.0, 38.0) } else { (7.0, 32.0) };
                paint::text_at(
                    &p,
                    Rect::from_min_size(Pos2::new(rect.min.x + 20.0, rect.min.y + title_dy), Vec2::new(620.0, 26.0)),
                    Align2::LEFT_CENTER,
                    title,
                    if skin.style == StyleId::McBling {
                        skin.font(Role::Display, 19.5)
                    } else {
                        skin.font(Role::Display, 19.0)
                    },
                    title_color,
                );
                paint::text_at(
                    &p,
                    Rect::from_min_size(Pos2::new(rect.min.x + 21.0, rect.min.y + sub_dy), Vec2::new(720.0, 18.0)),
                    Align2::LEFT_CENTER,
                    sub,
                    skin.font(Role::Body, 11.0),
                    sub_color,
                );

                // Right side: style button + date chip.
                let mut rui = child_ui_layout(
                    ui,
                    rect.shrink2(Vec2::new(26.0, 0.0)),
                    Layout::right_to_left(Align::Center),
                );
                rui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                let style_label = format!("Style · {}", self.style.meta().short);
                let btn = paint::button(&mut rui, &skin, &style_label, Some(Icon::Sliders), BtnKind::Soft, 32.0, 11.5);
                if btn.clicked() {
                    self.settings_open = true;
                }
                self.date_chip(&mut rui, &skin);
            });
    }

    fn date_chip(&self, ui: &mut Ui, skin: &Skin) {
        let text = format!("Fresh for {}", compiler::format_short_date(self.today)).to_uppercase();
        let font = skin.font(Role::Mono, 8.0);
        let tw = paint::text_width(ui, font.clone(), &text);
        let h = 30.0;
        let w = tw + 26.0 + 22.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
        let radius = if skin.style == StyleId::Y2k { 4.0 } else { h * 0.5 };
        skin.surface(ui.painter(), rect, radius, Surface::Chip);
        let p = ui.painter();
        icons::paint(
            p,
            Icon::Calendar,
            Rect::from_center_size(Pos2::new(rect.min.x + 17.0, rect.center().y), Vec2::splat(13.0)),
            skin.theme.accent_deep,
            1.4,
        );
        paint::text_at(
            p,
            Rect::from_min_size(Pos2::new(rect.min.x + 29.0, rect.min.y), Vec2::new(tw + 6.0, h)),
            Align2::LEFT_CENTER,
            &text,
            font,
            skin.theme.ink_2,
        );
    }

    // ------------------------------------------------------------------
    // Sidebar
    // ------------------------------------------------------------------

    fn sidebar(&mut self, ctx: &egui::Context) {
        let skin = self.skin();
        egui::SidePanel::left("rail")
            .exact_width(212.0)
            .resizable(false)
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let p = ui.painter().clone();
                let t = &skin.theme;
                let dark_side = skin.style == StyleId::Y2k;
                match skin.style {
                    StyleId::Neu => {
                        p.rect_filled(rect, Rounding::ZERO, alpha(t.bg, 235));
                        p.line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0_f32, alpha(t.line_strong, 40)));
                    }
                    StyleId::Y2k => {
                        p.rect_filled(rect, Rounding::ZERO, rgb(11, 17, 25));
                        skin.top_cap(&p, rect, Rounding::ZERO, 0.3, alpha(rgb(26, 40, 54), 160));
                        // brushed horizontal micro-lines
                        let mut y = rect.min.y + 6.0;
                        while y < rect.max.y {
                            p.line_segment([Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)], Stroke::new(1.0_f32, alpha(t.accent_hi, 7)));
                            y += 5.0;
                        }
                        p.line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0_f32, alpha(t.accent_hi, 110)));
                    }
                    StyleId::McBling => {
                        p.rect_filled(rect, Rounding::ZERO, rgb(255, 226, 243));
                        bling_dots(&p, rect, t.accent, 30.0, 0.5);
                        p.line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(2.0_f32, alpha(t.accent, 170)));
                    }
                    StyleId::Aero => {
                        p.rect_filled(rect, Rounding::ZERO, alpha(Color32::WHITE, 142));
                        skin.top_cap(&p, rect, Rounding::ZERO, 0.35, alpha(Color32::WHITE, 80));
                        p.line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0_f32, alpha(Color32::WHITE, 210)));
                    }
                }

                let inner = rect.shrink2(Vec2::new(14.0, 14.0));
                let mut ui = child_ui(ui, inner);
                let w = inner.width();

                // Brand
                let (brand, _) = ui.allocate_exact_size(Vec2::new(w, 44.0), Sense::hover());
                let mark = Rect::from_min_size(brand.min, Vec2::splat(38.0));
                let mark_radius = if skin.style == StyleId::Y2k { 5.0 } else if skin.style == StyleId::Aero { 13.0 } else { 12.0 };
                match skin.style {
                    StyleId::Y2k => {
                        p.rect_filled(mark, Rounding::same(mark_radius), rgb(4, 8, 12));
                        p.rect_stroke(mark, Rounding::same(mark_radius), Stroke::new(1.0_f32, alpha(t.accent_hi, 190)));
                    }
                    StyleId::McBling => {
                        p.rect_filled(mark, Rounding::same(mark_radius), t.dark);
                        p.rect_stroke(mark, Rounding::same(mark_radius), Stroke::new(1.6_f32, t.red));
                    }
                    StyleId::Aero => {
                        p.rect_filled(mark, Rounding::same(mark_radius), rgb(10, 66, 86));
                        p.rect_stroke(mark, Rounding::same(mark_radius), Stroke::new(1.0_f32, alpha(Color32::WHITE, 130)));
                    }
                    StyleId::Neu => skin.surface(&p, mark, mark_radius, Surface::Dark),
                }
                paint::text_at(
                    &p,
                    Rect::from_center_size(mark.center() - Vec2::new(4.0, 0.0), Vec2::new(16.0, 20.0)),
                    Align2::CENTER_CENTER,
                    ">",
                    skin.font(Role::MonoBold, 14.0),
                    Color32::WHITE,
                );
                paint::text_at(
                    &p,
                    Rect::from_center_size(mark.center() + Vec2::new(8.0, 3.0), Vec2::new(12.0, 14.0)),
                    Align2::CENTER_CENTER,
                    "_",
                    skin.font(Role::MonoBold, 13.0),
                    t.accent_hi,
                );
                paint::text_at(
                    &p,
                    Rect::from_min_size(Pos2::new(mark.max.x + 10.0, brand.center().y - 12.0), Vec2::new(120.0, 24.0)),
                    Align2::LEFT_CENTER,
                    "PROmpt",
                    skin.font(Role::Display, 19.0),
                    if dark_side { t.on_dark } else { t.ink },
                );
                ui.add_space(18.0);

                let label_color = if dark_side { t.on_dark_muted } else { t.muted };
                paint::text_block(&mut ui, skin.font(Role::Mono, 7.5), label_color, "WORKSPACE", w);
                ui.add_space(8.0);

                let nav = [
                    (View::Forge, Icon::Prompt, "Forge"),
                    (View::Library, Icon::Book, "Mega Library"),
                    (View::Sources, Icon::Sources, "Sources"),
                ];
                for (view, icon, label) in nav {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 38.0), Sense::click());
                    let active = self.view == view;
                    let radius = if skin.style == StyleId::Y2k { 5.0 } else { 12.0 };
                    if active {
                        skin.surface(ui.painter(), rect, radius, Surface::ChipOn);
                    } else if resp.hovered() {
                        let hover_c = if dark_side { t.accent_hi } else { t.accent };
                        ui.painter().rect_filled(rect, Rounding::same(radius), alpha(hover_c, 26));
                    }
                    let fg = if active {
                        t.on_dark
                    } else if dark_side {
                        t.on_dark_body
                    } else {
                        t.ink_2
                    };
                    icons::paint(
                        ui.painter(),
                        icon,
                        Rect::from_center_size(Pos2::new(rect.min.x + 20.0, rect.center().y), Vec2::splat(17.0)),
                        if active { t.accent_hi } else { fg },
                        1.7,
                    );
                    paint::text_at(
                        ui.painter(),
                        Rect::from_min_size(Pos2::new(rect.min.x + 40.0, rect.min.y), Vec2::new(w - 44.0, 38.0)),
                        Align2::LEFT_CENTER,
                        label,
                        skin.font(Role::Semi, 12.5),
                        fg,
                    );
                    if resp.has_focus() {
                        paint::focus_ring(ui.painter(), rect, radius, skin.style, t.focus);
                    }
                    if resp.clicked() {
                        self.view = view;
                    }
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.add_space(5.0);
                }

                // Bottom block: appearance card above a footer pinned to the bottom.
                let remaining = ui.available_height();
                ui.add_space((remaining - 212.0 - 26.0).max(8.0));
                let ap_top = ui.cursor().top();
                paint::text_block(&mut ui, skin.font(Role::Mono, 7.5), label_color, "APPEARANCE", w);
                if skin.style == StyleId::McBling {
                    // "xoxo" seal: a small sticker on the label row, out of every text column.
                    paint::text_at(
                        &p,
                        Rect::from_min_size(Pos2::new(inner.min.x, ap_top - 1.0), Vec2::new(w, 12.0)),
                        Align2::RIGHT_CENTER,
                        "xoxo",
                        skin.font(Role::Display, 11.0),
                        t.accent_deep,
                    );
                }
                ui.add_space(6.0);
                let meta = self.style.meta();
                // The appearance card takes the rail's own surface: dark HUD card on the Y2K
                // rail, light glass on Aero, and the standard card on Neu and McBling.
                let ap_card = match skin.style {
                    StyleId::Y2k => egui::Frame::none()
                        .fill(rgb(9, 15, 23))
                        .stroke(Stroke::new(1.0_f32, rgb(52, 88, 108)))
                        .rounding(skin.round(16.0))
                        .shadow(egui::epaint::Shadow {
                            offset: Vec2::new(4.0, 4.0),
                            blur: 0.0,
                            spread: 0.0,
                            color: alpha(rgb(0, 0, 0), 160),
                        })
                        .inner_margin(egui::Margin::same(10.0)),
                    StyleId::Aero => egui::Frame::none()
                        .fill(alpha(Color32::WHITE, 70))
                        .stroke(Stroke::new(1.0_f32, alpha(Color32::WHITE, 205)))
                        .rounding(skin.round(16.0))
                        .shadow(egui::epaint::Shadow {
                            offset: Vec2::new(0.0, 6.0),
                            blur: 14.0,
                            spread: 0.0,
                            color: alpha(t.shadow.to_opaque(), 55),
                        })
                        .inner_margin(egui::Margin::same(10.0)),
                    _ => skin.card_frame(16.0, 10.0),
                };
                let ap_title = if skin.style == StyleId::Y2k { t.on_dark } else { t.ink };
                let ap_era = if skin.style == StyleId::Y2k { t.accent_hi } else { t.accent_deep };
                let ap_body = if skin.style == StyleId::Y2k { t.on_dark_muted } else { t.muted };
                let card = ap_card.show(&mut ui, |ui| {
                    let inner_w = ui.available_width();
                    let (preview, _) = ui.allocate_exact_size(Vec2::new(inner_w, 42.0), Sense::hover());
                    paint::preview_art(ui.painter(), preview, self.style, self.time);
                    if skin.style == StyleId::McBling {
                        // Gold star sticker on the active style card.
                        let c = Pos2::new(preview.max.x - 13.0, preview.min.y + 13.0);
                        ui.painter().circle_filled(c, 9.0, t.gold);
                        ui.painter().circle_stroke(c, 8.5, Stroke::new(1.2_f32, Color32::WHITE));
                        icons::paint(ui.painter(), Icon::Star, Rect::from_center_size(c, Vec2::splat(11.0)), t.ink, 1.6);
                    }
                    ui.add_space(6.0);
                    if skin.style == StyleId::McBling {
                        // Script display type is hard to read at 2 lines and small sizes; Fredoka Semi stays clear.
                        paint::text_block(ui, skin.font(Role::Semi, 13.0), ap_title, meta.name, inner_w);
                    } else {
                        paint::text_block(ui, skin.font(Role::Display, 13.5), ap_title, meta.name, inner_w);
                    }
                    ui.add_space(1.0);
                    paint::text_block(ui, skin.font(Role::Mono, 7.0), ap_era, &meta.era.to_uppercase(), inner_w);
                    ui.add_space(3.0);
                    paint::text_block(ui, skin.font(Role::Body, 10.0), ap_body, "Change style in Settings", inner_w);
                });
                let click = ui.interact(card.response.rect, ui.id().with("style_card"), Sense::click());
                if click.has_focus() {
                    paint::focus_ring(ui.painter(), card.response.rect, 16.0, skin.style, t.focus);
                }
                if click.clicked() {
                    self.settings_open = true;
                }
                if click.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                paint::text_at(
                    &p,
                    Rect::from_min_size(Pos2::new(inner.min.x, inner.max.y - 16.0), Vec2::new(w, 14.0)),
                    Align2::LEFT_CENTER,
                    "V2.0 · RUST + EGUI · LOCAL-FIRST, OFFLINE",
                    skin.font(Role::Mono, 6.8),
                    label_color,
                );
            });
    }

    // ------------------------------------------------------------------
    // Status bar
    // ------------------------------------------------------------------

    fn statusbar(&mut self, ctx: &egui::Context) {
        let skin = self.skin();
        egui::TopBottomPanel::bottom("statusbar")
            .exact_height(26.0)
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let p = ui.painter().clone();
                let t = &skin.theme;
                let dark_bg = match skin.style {
                    StyleId::Y2k => rgb(7, 12, 18),
                    StyleId::McBling => t.dark,
                    StyleId::Aero => alpha(rgb(5, 44, 60), 235),
                    StyleId::Neu => t.dark,
                };
                p.rect_filled(rect, Rounding::ZERO, dark_bg);
                match skin.style {
                    StyleId::Y2k => {
                        p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, alpha(t.accent_hi, 120)));
                    }
                    StyleId::McBling => {
                        p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.5_f32, t.red));
                    }
                    StyleId::Aero => {
                        p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, alpha(Color32::WHITE, 100)));
                    }
                    StyleId::Neu => {}
                }
                let fg = alpha(t.on_dark_muted, 235);
                // left: status dot + text
                p.circle_filled(Pos2::new(rect.min.x + 16.0, rect.center().y), 3.0, match skin.style {
                    StyleId::Y2k => t.accent,
                    StyleId::McBling => t.accent_hi,
                    StyleId::Aero => t.good_hi,
                    StyleId::Neu => t.accent_hi,
                });
                paint::text_at(
                    &p,
                    Rect::from_min_size(Pos2::new(rect.min.x + 26.0, rect.min.y), Vec2::new(520.0, 26.0)),
                    Align2::LEFT_CENTER,
                    "Local-first · no account · offline · saved on this device",
                    skin.font(Role::Mono, 7.5),
                    fg,
                );
                let right = format!(
                    "{} habits · {} templates · {} sources · {}",
                    self.db.habits.len(),
                    self.db.templates.len(),
                    self.db.sources.len(),
                    meta_short(self.style)
                );
                paint::text_at(
                    &p,
                    Rect::from_min_size(Pos2::new(rect.max.x - 520.0, rect.min.y), Vec2::new(504.0, 26.0)),
                    Align2::RIGHT_CENTER,
                    &right.to_uppercase(),
                    skin.font(Role::Mono, 7.5),
                    fg,
                );
            });
    }

    // ------------------------------------------------------------------
    // Workspace canvas
    // ------------------------------------------------------------------

    fn workspace(&mut self, ctx: &egui::Context) {
        let skin = self.skin();
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let t = &skin.theme;
                let p = ui.painter().clone();
                match skin.style {
                    StyleId::Y2k => {
                        // HUD grid + readout painted over the metal backdrop.
                        let step = 64.0;
                        let mut x = full.min.x + 24.0;
                        while x < full.max.x {
                            p.line_segment([Pos2::new(x, full.min.y), Pos2::new(x, full.max.y)], Stroke::new(1.0_f32, alpha(t.accent_hi, 18)));
                            x += step;
                        }
                        let mut y = full.min.y + 24.0;
                        while y < full.max.y {
                            p.line_segment([Pos2::new(full.min.x, y), Pos2::new(full.max.x, y)], Stroke::new(1.0_f32, alpha(t.accent_hi, 18)));
                            y += step;
                        }
                    }
                    StyleId::McBling => {
                        for i in 0..22 {
                            let fx = ((i * 73) % 97) as f32 / 97.0;
                            let fy = ((i * 41) % 53) as f32 / 53.0;
                            // Twinkle only when surfaces are animated.
                            let tw = if self.animate {
                                0.5 + 0.5 * ((self.time as f32) * 1.7 + i as f32 * 1.3).sin()
                            } else {
                                0.66
                            };
                            let size = 6.0 + (i % 3) as f32 * 3.0 + tw * 2.0;
                            let center = Pos2::new(full.min.x + fx * full.width(), full.min.y + fy * full.height());
                            let color = if i % 4 == 0 { rgb(255, 255, 255) } else if i % 4 == 1 { rgb(255, 212, 71) } else { rgb(255, 120, 190) };
                            icons::paint(&p, Icon::Spark, Rect::from_center_size(center, Vec2::splat(size)), alpha(color, (90.0 + 120.0 * tw) as u8), 1.2);
                        }
                    }
                    _ => {}
                }

                let content = full.shrink2(Vec2::new(14.0, 12.0));
                let mut cui = child_ui(ui, content);
                cui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                match self.view {
                    View::Forge => self.forge_view(&mut cui),
                    View::Library => self.library_view(&mut cui),
                    View::Sources => self.sources_view(&mut cui),
                }
            });
    }

    // ------------------------------------------------------------------
    // Toast
    // ------------------------------------------------------------------

    fn toast_overlay(&mut self, ctx: &egui::Context) {
        let Some((message, _)) = self.toast.clone() else { return };
        let skin = self.skin();
        let t = &skin.theme;
        egui::Area::new(Id::new("toast"))
            .order(egui::Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, [-24.0, -38.0])
            .interactable(false)
            .show(ctx, |ui| {
                let font = skin.font(Role::Semi, 11.0);
                let galley = ui.painter().layout(message, font.clone(), t.on_dark, 420.0);
                let w = galley.size().x + 46.0;
                let h = galley.size().y + 18.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h.max(36.0)), Sense::hover());
                skin.surface(ui.painter(), rect, if skin.style == StyleId::Y2k { 4.0 } else { 12.0 }, Surface::Dark);
                let p = ui.painter();
                icons::paint(
                    p,
                    Icon::Check,
                    Rect::from_center_size(Pos2::new(rect.min.x + 20.0, rect.center().y), Vec2::splat(14.0)),
                    t.accent_hi,
                    1.7,
                );
                p.galley(Pos2::new(rect.min.x + 34.0, rect.center().y - galley.size().y * 0.5), galley, t.on_dark);
            });
    }
}

fn meta_short(style: StyleId) -> &'static str {
    style.meta().short
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.update_inner(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.dirty {
            self.save_state();
        }
    }
}

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

/// Deterministic pink polka dots used by the McBling backdrop.
pub fn bling_dots(p: &egui::Painter, rect: Rect, color: Color32, spacing: f32, alpha_factor: f32) {
    let a = ((color.a() as f32) * alpha_factor) as u8;
    let color = alpha(color, a);
    let mut row = 0;
    let mut y = rect.min.y + spacing * 0.5;
    while y < rect.max.y {
        let mut x = rect.min.x + if row % 2 == 0 { spacing * 0.5 } else { spacing };
        while x < rect.max.x {
            p.circle_filled(Pos2::new(x, y), 2.2, color);
            x += spacing;
        }
        y += spacing * 0.78;
        row += 1;
    }
}

pub fn child_ui(ui: &mut Ui, rect: Rect) -> Ui {
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::Min)));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}

pub fn child_ui_layout(ui: &mut Ui, rect: Rect, layout: Layout) -> Ui {
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}

/// Opens a URL in the default browser.
pub fn open_url(url: &str) {
    let _ = open::that(url);
}
