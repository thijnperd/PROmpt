//! Forge view: rough prompt pane, forged output pane, and agent controls pane.

use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, Margin, Pos2, Rect, Rounding, ScrollArea, Sense, Stroke,
    TextEdit, Ui, Vec2,
};
use egui::text::LayoutJob;

use crate::app::{child_ui, child_ui_layout, App};
use crate::compiler::ForgedPrompt;
use crate::data::ToggleDef;
use crate::fonts::Role;
use crate::icons::{self, Icon};
use crate::paint::{self, alpha, rgb, BtnKind, Skin, Surface};
use crate::theme::StyleId;

fn toggle_icon(id: &str) -> Icon {
    match id {
        "research" => Icon::Search,
        "plan" => Icon::Book,
        "questions" => Icon::Spark,
        "explore" => Icon::Prompt,
        "subagents" => Icon::Sources,
        "tdd" => Icon::Check,
        "review" => Icon::Star,
        "docs" => Icon::Book,
        "security" => Icon::Lock,
        "accessibility" => Icon::Heart,
        "performance" => Icon::Spark,
        "commit" => Icon::Check,
        "push" => Icon::ArrowUp,
        _ => Icon::Sliders,
    }
}

#[derive(Debug)]
enum Block {
    Para(String),
    Bullets(Vec<String>),
    Nums(Vec<String>),
    Request(String),
}

fn parse_blocks(body: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut para: Vec<String> = Vec::new();
    let mut bullets: Vec<String> = Vec::new();
    let mut nums: Vec<String> = Vec::new();
    let mut request: Vec<String> = Vec::new();

    fn flush_para(para: &mut Vec<String>, blocks: &mut Vec<Block>) {
        if !para.is_empty() {
            blocks.push(Block::Para(para.join(" ")));
            para.clear();
        }
    }
    fn flush_bullets(bullets: &mut Vec<String>, blocks: &mut Vec<Block>) {
        if !bullets.is_empty() {
            blocks.push(Block::Bullets(std::mem::take(bullets)));
        }
    }
    fn flush_nums(nums: &mut Vec<String>, blocks: &mut Vec<Block>) {
        if !nums.is_empty() {
            blocks.push(Block::Nums(std::mem::take(nums)));
        }
    }

    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            flush_para(&mut para, &mut blocks);
            flush_bullets(&mut bullets, &mut blocks);
            flush_nums(&mut nums, &mut blocks);
            continue;
        }
        if trimmed == "--- REQUEST ---" {
            flush_para(&mut para, &mut blocks);
            flush_bullets(&mut bullets, &mut blocks);
            flush_nums(&mut nums, &mut blocks);
            if !request.is_empty() {
                blocks.push(Block::Request(request.join("\n")));
                request.clear();
            }
            continue;
        }
        if !request.is_empty() {
            request.push(line.to_string());
            continue;
        }
        if let Some(rest) = line.strip_prefix("- ") {
            flush_para(&mut para, &mut blocks);
            flush_nums(&mut nums, &mut blocks);
            bullets.push(rest.to_string());
            continue;
        }
        if let Some(rest) = line.strip_prefix("• ") {
            flush_para(&mut para, &mut blocks);
            flush_nums(&mut nums, &mut blocks);
            bullets.push(rest.to_string());
            continue;
        }
        if let Some(dot) = line.find(". ") {
            if dot > 0 && dot <= 2 && line[..dot].chars().all(|c| c.is_ascii_digit()) {
                flush_para(&mut para, &mut blocks);
                flush_bullets(&mut bullets, &mut blocks);
                nums.push(line[dot + 2..].to_string());
                continue;
            }
        }
        flush_bullets(&mut bullets, &mut blocks);
        flush_nums(&mut nums, &mut blocks);
        para.push(trimmed.to_string());
    }
    flush_para(&mut para, &mut blocks);
    flush_bullets(&mut bullets, &mut blocks);
    flush_nums(&mut nums, &mut blocks);
    if !request.is_empty() {
        blocks.push(Block::Request(request.join("\n")));
    }
    blocks
}

fn bullet_row(ui: &mut Ui, skin: &Skin, text: &str, width: f32, marker: Option<&str>) {
    let marker_w = if marker.is_some() { 22.0 } else { 15.0 };
    let color = skin.theme.on_dark_body;
    let galley = ui.painter().layout(text.to_owned(), skin.font(Role::Body, 12.0), color, (width - marker_w).max(40.0));
    let h = galley.size().y.max(16.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let p = ui.painter();
    match marker {
        Some(num) => {
            paint::text_at(
                p,
                Rect::from_min_size(rect.min, Vec2::new(marker_w, 16.0)),
                Align2::LEFT_TOP,
                num,
                skin.font(Role::Mono, 8.5),
                skin.theme.accent_hi,
            );
        }
        None => {
            p.circle_filled(Pos2::new(rect.min.x + 4.0, rect.min.y + 8.0), 2.5, skin.theme.accent_hi);
        }
    }
    p.galley(Pos2::new(rect.min.x + marker_w, rect.min.y), galley, color);
}

fn render_prompt_body(ui: &mut Ui, skin: &Skin, body: &str, width: f32) {
    let blocks = parse_blocks(body);
    for block in blocks {
        match block {
            Block::Para(text) => {
                paint::text_block(ui, skin.font(Role::Body, 12.0), skin.theme.on_dark_body, &text, width);
                ui.add_space(7.0);
            }
            Block::Bullets(items) => {
                for item in &items {
                    bullet_row(ui, skin, item, width, None);
                    ui.add_space(4.0);
                }
                ui.add_space(4.0);
            }
            Block::Nums(items) => {
                for (i, item) in items.iter().enumerate() {
                    bullet_row(ui, skin, item, width, Some(&format!("{}.", i + 1)));
                    if i + 1 < items.len() {
                        ui.add_space(4.0);
                    }
                }
                ui.add_space(4.0);
            }
            Block::Request(text) => {
                let inner_w = (width - 24.0).max(60.0);
                let galley = ui
                    .painter()
                    .layout(text, skin.font(Role::Code, 11.0), skin.theme.on_dark, inner_w);
                let h = galley.size().y + 20.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
                let p = ui.painter();
                let (fill, border) = match skin.style {
                    StyleId::Y2k => (rgb(4, 9, 14), alpha(skin.theme.accent_hi, 150)),
                    StyleId::McBling => (rgb(20, 9, 13), alpha(skin.theme.red, 180)),
                    StyleId::Aero => (alpha(rgb(3, 30, 44), 175), alpha(Color32::WHITE, 110)),
                    StyleId::Neu => (skin.theme.dark, alpha(skin.theme.accent_hi, 120)),
                };
                let radius = if skin.style == StyleId::Y2k { 4.0 } else { 10.0 };
                p.rect_filled(rect, Rounding::same(radius), fill);
                p.rect_stroke(rect, Rounding::same(radius), Stroke::new(1.0_f32, border));
                p.galley(Pos2::new(rect.min.x + 12.0, rect.min.y + 10.0), galley, skin.theme.on_dark);
                ui.add_space(8.0);
            }
        }
    }
}

fn pill_job(skin: &Skin, parts: &[(&str, Color32, bool)]) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    for (text, color, bold) in parts {
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id: skin.font(if *bold { Role::MonoBold } else { Role::Mono }, 8.0),
                color: *color,
                ..Default::default()
            },
        );
    }
    job
}

impl App {
    pub(super) fn forge_view(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        let gap = 12.0;
        let three = area.width() >= 1150.0;
        let (left_w, out_w, ctl_w) = if three {
            let out_w = (area.width() * 0.305).clamp(304.0, 392.0);
            let ctl_w = (area.width() * 0.285).clamp(288.0, 360.0);
            (area.width() - out_w - ctl_w - gap * 2.0, out_w, ctl_w)
        } else {
            let left_w = (area.width() - gap) * 0.5;
            (left_w, area.width() - gap - left_w, 0.0)
        };
        let left = Rect::from_min_size(area.min, Vec2::new(left_w, area.height()));
        self.prompt_pane(ui, left);
        let out = Rect::from_min_size(Pos2::new(left.max.x + gap, area.min.y), Vec2::new(out_w, area.height()));
        self.output_pane(ui, out);
        if three {
            let ctl = Rect::from_min_size(Pos2::new(out.max.x + gap, area.min.y), Vec2::new(ctl_w, area.height()));
            self.controls_pane(ui, ctl);
        }
    }

    // ------------------------------------------------------------------
    // Left pane: rough prompt
    // ------------------------------------------------------------------

    fn prompt_pane(&mut self, parent: &mut Ui, rect: Rect) {
        let skin = self.skin();
        let t = &skin.theme;
        let p = parent.painter().clone();
        skin.surface(&p, rect, t.r_xl, Surface::Panel);
        let inner = rect.shrink2(Vec2::new(18.0, 16.0));
        let mut ui = child_ui(parent, inner);
        let w = ui.available_width();

        // Header row
        let (row, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
        paint::text_at(
            &p,
            Rect::from_min_size(row.min, Vec2::new(w - 62.0, 26.0)),
            Align2::LEFT_CENTER,
            "Your rough prompt",
            skin.font(Role::Display, if skin.style == StyleId::Y2k { 16.0 } else { 18.5 }),
            t.ink,
        );
        let pill = Rect::from_min_size(Pos2::new(row.max.x - 56.0, row.center().y - 10.0), Vec2::new(56.0, 20.0));
        skin.surface(&p, pill, if skin.style == StyleId::Y2k { 3.0 } else { 10.0 }, Surface::Chip);
        // Y2K keeps acid lime for the primary action; the live dot goes ice cyan.
        let live_dot = if skin.style == StyleId::Y2k { t.accent_hi } else { t.accent };
        p.circle_filled(Pos2::new(pill.min.x + 13.0, pill.center().y), 3.0, live_dot);
        paint::text_at(
            &p,
            Rect::from_min_size(Pos2::new(pill.min.x + 21.0, pill.min.y), Vec2::new(34.0, pill.height())),
            Align2::LEFT_CENTER,
            "LIVE",
            skin.font(Role::Mono, 7.5),
            if skin.style == StyleId::Y2k { t.ink } else { t.ink_2 },
        );
        ui.add_space(2.0);
        paint::text_block(
            &mut ui,
            skin.font(Role::Semi, 11.0),
            t.muted,
            "Paste it as you would type it. Typos welcome.",
            w,
        );
        ui.add_space(10.0);

        let has_raw = !self.raw.is_empty();
        let meta_h = 26.0;
        let hint_h = 46.0;
        let samples_h = 76.0;
        let reserved = meta_h + 8.0 + hint_h + 10.0 + samples_h + 6.0;
        let well_h = (ui.available_height() - reserved).max(112.0);

        let well_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(w, well_h));
        skin.surface(&p, well_rect, t.r_md, Surface::Well);
        let edit_rect = well_rect.shrink2(Vec2::new(12.0, 10.0));
        let (text_color, hint_color) = match skin.style {
            StyleId::Y2k => (t.on_dark, alpha(t.on_dark_muted, 185)),
            StyleId::McBling => (t.ink, rgb(196, 120, 158)),
            StyleId::Aero => (t.ink, rgb(92, 128, 148)),
            StyleId::Neu => (t.ink, rgb(107, 113, 124)),
        };
        let mut edit_ui = child_ui(&mut ui, edit_rect);
        let rows = (((edit_rect.height() - 6.0) / 21.0).floor() as usize).max(4);
        let hint = self.db.initial_prompt.clone();
        let font = skin.font(Role::Body, 14.0);
        ScrollArea::vertical()
            .id_salt("raw_prompt_scroll")
            .auto_shrink([false, false])
            .show(&mut edit_ui, |ui| {
                ui.add(
                    TextEdit::multiline(&mut self.raw)
                        .frame(false)
                        .font(font.clone())
                        .text_color(text_color)
                        .hint_text(egui::RichText::new(hint).color(hint_color).font(font))
                        .desired_rows(rows)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::same(0.0)),
                );
            });
        ui.allocate_rect(well_rect, Sense::hover());
        ui.add_space(8.0);

        // Character count + Clear
        let (meta_rect, _) = ui.allocate_exact_size(Vec2::new(w, meta_h), Sense::hover());
        paint::text_at(
            &p,
            Rect::from_min_size(Pos2::new(meta_rect.min.x + 2.0, meta_rect.min.y), Vec2::new(w - 110.0, meta_h)),
            Align2::LEFT_CENTER,
            &format!("{} CHARACTERS", self.raw.chars().count()),
            skin.font(Role::Mono, 8.0),
            t.muted,
        );
        if has_raw {
            let mut rui = child_ui_layout(&mut ui, meta_rect, egui::Layout::right_to_left(Align::Center));
            if paint::button(&mut rui, &skin, "Clear", Some(Icon::Trash), BtnKind::Ghost, 24.0, 10.5).clicked() {
                self.raw.clear();
                self.mark_dirty();
            }
        }
        ui.add_space(8.0);

        // Hint bar
        let hint_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(w, hint_h));
        skin.surface(&p, hint_rect, t.r_md, Surface::InsetBar);
        let hint_fg = if skin.style == StyleId::Y2k { t.on_dark_body } else { t.muted };
        let code_fg = if skin.style == StyleId::Y2k { t.accent_hi } else { t.accent_deep };
        let info_c = code_fg;
        let info_center = Pos2::new(hint_rect.min.x + 18.0, hint_rect.center().y);
        p.circle_stroke(info_center, 6.5, Stroke::new(1.3_f32, info_c));
        paint::text_at(
            &p,
            Rect::from_center_size(info_center, Vec2::new(14.0, 14.0)),
            Align2::CENTER_CENTER,
            "i",
            skin.font(Role::MonoBold, 7.5),
            info_c,
        );
        let mut job = LayoutJob::default();
        job.wrap.max_width = (hint_rect.width() - 46.0).max(60.0);
        let body_font = skin.font(Role::Body, 10.5);
        let code_font = skin.font(Role::Mono, 9.0);
        let mut push = |text: &str, code: bool| {
            job.append(
                text,
                0.0,
                egui::TextFormat {
                    font_id: if code { code_font.clone() } else { body_font.clone() },
                    color: if code { code_fg } else { hint_fg },
                    ..Default::default()
                },
            );
        };
        push("Type ", false);
        push("/research", true);
        push(" before a topic to force a research brief. ", false);
        push("/plan", true);
        push(", ", false);
        push("/review", true);
        push(", ", false);
        push("/build", true);
        push(", ", false);
        push("/write", true);
        push(", ", false);
        push("/data", true);
        push(" or ", false);
        push("/refactor", true);
        push(" also work.", false);
        let galley = ui.fonts(|f| f.layout_job(job));
        p.galley(
            Pos2::new(hint_rect.min.x + 34.0, hint_rect.center().y - galley.size().y * 0.5),
            galley,
            hint_fg,
        );
        ui.allocate_rect(hint_rect, Sense::hover());
        ui.add_space(10.0);

        // Samples
        paint::text_block(&mut ui, skin.font(Role::Mono, 8.0), t.muted, "TRY A ROUGH ASK", w);
        ui.add_space(6.0);
        let samples = self.db.samples.clone();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for sample in &samples {
                let current = self.raw == sample.text;
                let kind = if current { BtnKind::ChipOn } else { BtnKind::Chip };
                if paint::button(ui, &skin, &sample.label, None, kind, 28.0, 11.0).clicked() {
                    self.raw = sample.text.clone();
                    self.mark_dirty();
                }
            }
        });
    }

    // ------------------------------------------------------------------
    // Middle pane: forged output
    // ------------------------------------------------------------------

    fn output_pane(&mut self, parent: &mut Ui, rect: Rect) {
        let skin = self.skin();
        let t = &skin.theme;
        let ctx = parent.ctx().clone();
        let p = parent.painter().clone();
        skin.surface(&p, rect, t.r_xl, Surface::Dark);
        let inner = rect.shrink2(Vec2::new(16.0, 16.0));
        let mut ui = child_ui(parent, inner);
        let w = ui.available_width();
        let forged = self.forged.clone();

        // Header row
        let (row, _) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::hover());
        let title_font = skin.font(Role::Display, if skin.style == StyleId::Y2k { 17.0 } else { 19.0 });
        paint::text_at(
            &p,
            Rect::from_min_size(row.min, Vec2::new(w - 184.0, 34.0)),
            Align2::LEFT_CENTER,
            "Forged prompt",
            title_font,
            t.on_dark,
        );
        let mut aui = child_ui_layout(&mut ui, row, egui::Layout::right_to_left(Align::Center));
        aui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
        if let Some(f) = &forged {
            let copied = self.copy_flash_until > self.time;
            let copy_resp = paint::button(
                &mut aui,
                &skin,
                if copied { "Copied" } else { "Copy" },
                Some(if copied { Icon::Check } else { Icon::Copy }),
                BtnKind::Primary,
                32.0,
                11.5,
            );
            if copy_resp.clicked() {
                ctx.copy_text(f.text.clone());
                self.copy_flash_until = self.time + 2.2;
            }
            let save_resp = paint::button(&mut aui, &skin, "Save .md", Some(Icon::Download), BtnKind::Soft, 32.0, 11.5);
            if save_resp.clicked() {
                self.save_prompt_file(f);
            }
        }
        ui.add_space(10.0);

        let Some(f) = forged else {
            self.empty_output(&mut ui, &skin, w);
            return;
        };

        // Stats row: intent pill, then as many stat pills as fit.
        let (stats_rect, _) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::hover());
        let y = stats_rect.center().y;
        let intent_text = f.intent_label.to_uppercase();
        let iw = paint::text_width(&ui, skin.font(Role::MonoBold, 8.0), &intent_text) + 20.0;
        let intent_rect = Rect::from_min_size(Pos2::new(stats_rect.min.x, y - 11.0), Vec2::new(iw, 22.0));
        skin.surface(&p, intent_rect, 11.0, Surface::AccentPill);
        paint::text_at(&p, intent_rect, Align2::CENTER_CENTER, &intent_text, skin.font(Role::MonoBold, 8.0), t.accent_on);
        let mut x = intent_rect.max.x + 6.0;
        let limit = stats_rect.max.x - 2.0;
        let pill_radius = if skin.style == StyleId::Y2k { 3.0 } else { 11.0 };
        let mut put = |parts: &[(&str, Color32, bool)]| {
            let galley = ui.fonts(|f| f.layout_job(pill_job(&skin, parts)));
            let pw = galley.size().x + 18.0;
            if x + pw > limit {
                return;
            }
            let rect = Rect::from_min_size(Pos2::new(x, y - 11.0), Vec2::new(pw, 22.0));
            skin.surface(&p, rect, pill_radius, Surface::DarkWell);
            p.galley(Pos2::new(rect.min.x + 9.0, y - galley.size().y * 0.5), galley, Color32::WHITE);
            x += pw + 6.0;
        };
        put(&[
            ("COV ", t.on_dark_muted, false),
            (&format!("{}", f.raw_score), t.on_dark, true),
            (" → ", t.accent_hi, false),
            (&format!("{}", f.score), t.good_hi, true),
            ("/10", t.on_dark_muted, false),
        ]);
        put(&[("~", t.on_dark_muted, false), (&format!("{}", f.tokens), t.on_dark, true), (" TOKENS", t.on_dark_muted, false)]);
        put(&[(&format!("{}", f.words), t.on_dark, true), (" WORDS", t.on_dark_muted, false)]);
        ui.add_space(8.0);

        // Upgrades disclosure height
        let footer_h = 38.0;
        let up_w = (w - 26.0).max(80.0);
        let up_galleys: Vec<_> = f
            .upgrades
            .iter()
            .map(|u| p.layout(format!("— {u}"), skin.font(Role::Mono, 9.0), t.on_dark_muted, up_w))
            .collect();
        let up_inner: f32 = up_galleys.iter().map(|g| g.size().y).sum::<f32>()
            + (f.upgrades.len().saturating_sub(1)) as f32 * 6.0;
        let up_h = if self.show_upgrades { up_inner + 24.0 } else { 0.0 };
        let avail = ui.available_height();
        let body_h = (avail - footer_h - 8.0 - if self.show_upgrades { up_h + 8.0 } else { 0.0 }).max(120.0);

        let body_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(w, body_h));
        skin.surface(&p, body_rect, t.r_lg, Surface::DarkWell);
        let mut body_ui = child_ui(&mut ui, body_rect);
        body_ui.style_mut().visuals.widgets.inactive.bg_fill = alpha(t.on_dark, 75);
        body_ui.style_mut().visuals.widgets.hovered.bg_fill = alpha(t.accent_hi, 170);
        body_ui.style_mut().visuals.widgets.active.bg_fill = t.accent_hi;
        body_ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        body_ui.style_mut().spacing.scroll.bar_width = 5.0;
        ScrollArea::vertical()
            .id_salt("forged_scroll")
            .auto_shrink([false, false])
            .show(&mut body_ui, |ui| {
                let cw = ui.available_width().max(100.0);
                ui.add_space(2.0);
                for (idx, section) in f.sections.iter().enumerate() {
                    let (hrect, _) = ui.allocate_exact_size(Vec2::new(cw, 18.0), Sense::hover());
                    let hp = ui.painter();
                    hp.line_segment(
                        [Pos2::new(hrect.min.x, hrect.center().y), Pos2::new(hrect.min.x + 12.0, hrect.center().y)],
                        Stroke::new(2.0_f32, t.accent_hi),
                    );
                    paint::text_at(
                        hp,
                        Rect::from_min_size(Pos2::new(hrect.min.x + 18.0, hrect.min.y), Vec2::new(cw - 18.0, 18.0)),
                        Align2::LEFT_CENTER,
                        &section.title.to_uppercase(),
                        skin.font(Role::MonoBold, 8.0),
                        t.accent_hi,
                    );
                    ui.add_space(6.0);
                    render_prompt_body(ui, &skin, &section.body, cw);
                    if idx + 1 < f.sections.len() {
                        ui.add_space(12.0);
                    }
                }
                ui.add_space(12.0);
            });
        ui.allocate_rect(body_rect, Sense::hover());
        ui.add_space(8.0);

        // Upgrades panel
        if self.show_upgrades {
            let up_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(w, up_h));
            skin.surface(&p, up_rect, t.r_md, Surface::DarkWell);
            let mut y = up_rect.min.y + 12.0;
            for g in up_galleys {
                let h = g.size().y;
                p.galley(Pos2::new(up_rect.min.x + 13.0, y), g, t.on_dark_muted);
                y += h + 6.0;
            }
            ui.allocate_rect(up_rect, Sense::hover());
            ui.add_space(8.0);
        }

        // Footer disclosure
        let (foot, resp) = ui.allocate_exact_size(Vec2::new(w, footer_h), Sense::click());
        skin.surface(&p, foot, t.r_md, Surface::DarkWell);
        icons::paint(
            &p,
            Icon::Spark,
            Rect::from_center_size(Pos2::new(foot.min.x + 20.0, foot.center().y), Vec2::splat(14.0)),
            t.accent_hi,
            1.6,
        );
        paint::text_at(
            &p,
            Rect::from_min_size(Pos2::new(foot.min.x + 34.0, foot.min.y), Vec2::new(w - 140.0, footer_h)),
            Align2::LEFT_CENTER,
            "Why this is stronger",
            skin.font(Role::Semi, 11.5),
            t.on_dark,
        );
        paint::text_at(
            &p,
            Rect::from_min_size(Pos2::new(foot.max.x - 112.0, foot.min.y), Vec2::new(78.0, footer_h)),
            Align2::RIGHT_CENTER,
            &format!("{} UPGRADES", f.upgrades.len()),
            skin.font(Role::Mono, 8.0),
            t.on_dark_muted,
        );
        let chev_len = if self.show_upgrades { 6.0 } else { 6.0 };
        let chev_c = Pos2::new(foot.max.x - 20.0, foot.center().y);
        let chev = if self.show_upgrades {
            vec![
                Pos2::new(chev_c.x - chev_len, chev_c.y + 2.0),
                Pos2::new(chev_c.x, chev_c.y - 3.0),
                Pos2::new(chev_c.x + chev_len, chev_c.y + 2.0),
            ]
        } else {
            vec![
                Pos2::new(chev_c.x - chev_len, chev_c.y - 2.0),
                Pos2::new(chev_c.x, chev_c.y + 3.0),
                Pos2::new(chev_c.x + chev_len, chev_c.y - 2.0),
            ]
        };
        p.add(egui::Shape::line(chev, Stroke::new(1.6_f32, t.accent_hi)));
        if resp.has_focus() {
            paint::focus_ring(&p, foot, t.r_md, skin.style, t.focus);
        }
        if resp.clicked() {
            self.show_upgrades = !self.show_upgrades;
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
    }

    fn empty_output(&mut self, ui: &mut Ui, skin: &Skin, w: f32) {
        let t = &skin.theme;
        let p = ui.painter().clone();
        let body_h = ui.available_height().max(140.0);
        let body_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(w, body_h));
        skin.surface(&p, body_rect, t.r_lg, Surface::DarkWell);
        ui.allocate_rect(body_rect, Sense::hover());

        let content_w = (w - 56.0).clamp(140.0, 330.0);
        let desc = self
            .issue
            .clone()
            .unwrap_or_else(|| "Write an ask on the left. It becomes a dated, precise brief with your rules already inside.".to_string());
        let desc_g = p.layout(desc, skin.font(Role::Body, 11.5), t.on_dark_muted, content_w);
        let heading_font = skin.font(Role::Display, 19.0);
        let bullets = [
            "Paste the ask: type /research, /review, /plan, or /build to force the intent.",
            "Flip switches: each one adds concrete lines to the brief.",
            "Copy or save: copy writes the whole prompt, save writes a dated .md file.",
        ];
        let mut bullet_g = Vec::new();
        for b in bullets {
            let g = p.layout(b.to_owned(), skin.font(Role::Body, 11.0), t.on_dark_muted, content_w - 22.0);
            bullet_g.push(g);
        }
        let head_g = p.layout_no_wrap("Start with a rough ask".into(), heading_font, t.on_dark);
        let total = 26.0 + 10.0 + head_g.size().y + 8.0 + desc_g.size().y + 18.0
            + bullet_g.iter().map(|g| g.size().y + 8.0).sum::<f32>();
        let mut y = body_rect.center().y - total * 0.5;
        let cx = body_rect.center().x;

        paint::text_at(
            &p,
            Rect::from_min_size(Pos2::new(cx - 40.0, y), Vec2::new(80.0, 24.0)),
            Align2::CENTER_CENTER,
            ">_",
            skin.font(Role::MonoBold, 20.0),
            t.accent_hi,
        );
        y += 26.0 + 10.0;
        p.galley(Pos2::new(cx - head_g.size().x * 0.5, y), head_g.clone(), t.on_dark);
        y += head_g.size().y + 8.0;
        p.galley(Pos2::new(cx - desc_g.size().x * 0.5, y), desc_g.clone(), t.on_dark_muted);
        y += desc_g.size().y + 18.0;
        let bx = cx - content_w * 0.5;
        for g in bullet_g {
            let h = g.size().y;
            p.circle_filled(Pos2::new(bx + 4.0, y + 7.0), 2.4, t.accent_hi);
            p.galley(Pos2::new(bx + 16.0, y), g, t.on_dark_muted);
            y += h + 8.0;
        }
    }

    fn save_prompt_file(&mut self, f: &ForgedPrompt) {
        let name = format!("PROmpt-{}.md", f.iso_date);
        let path = super::downloads_path(&name);
        match std::fs::write(&path, &f.text) {
            Ok(_) => self.toast(format!("Saved {}", path.display())),
            Err(err) => self.toast(format!("Could not save: {err}")),
        }
    }

    // ------------------------------------------------------------------
    // Right pane: agent controls
    // ------------------------------------------------------------------

    fn controls_pane(&mut self, parent: &mut Ui, rect: Rect) {
        let skin = self.skin();
        let t = &skin.theme;
        let db = self.db;
        let p = parent.painter().clone();
        skin.surface(&p, rect, t.r_xl, Surface::Panel);
        let inner = rect.shrink2(Vec2::new(16.0, 16.0));
        let mut ui = child_ui(parent, inner);
        let w = ui.available_width();

        // Header row
        let (row, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
        let count_text = format!("{} OF {} ON", self.toggles.on_count(), db.toggle_ids.len());
        let cw = paint::text_width(&ui, skin.font(Role::Mono, 8.0), &count_text) + 20.0;
        paint::text_at(
            &p,
            Rect::from_min_size(row.min, Vec2::new(w - cw - 6.0, 26.0)),
            Align2::LEFT_CENTER,
            "Agent controls",
            skin.font(Role::Display, if skin.style == StyleId::Y2k { 16.0 } else { 18.0 }),
            t.ink,
        );
        let pill = Rect::from_min_size(Pos2::new(row.max.x - cw, row.center().y - 11.0), Vec2::new(cw, 22.0));
        skin.surface(&p, pill, 11.0, Surface::InsetBar);
        let count_fg = if skin.style == StyleId::Y2k { t.on_dark_body } else { t.ink_2 };
        paint::text_at(&p, pill, Align2::CENTER_CENTER, &count_text, skin.font(Role::Mono, 8.0), count_fg);
        ui.add_space(2.0);
        paint::text_block(
            &mut ui,
            skin.font(Role::Semi, 11.0),
            t.muted,
            "Flip what you want the AI to do. The prompt rewrites itself.",
            w,
        );
        ui.add_space(12.0);

        let rest_h = ui.available_height();
        let presets = db.presets.clone();
        let groups = db.toggle_groups.clone();
        let defs: Vec<ToggleDef> = db.toggle_defs.clone();
        let list_top = ui.cursor().top();
        ScrollArea::vertical()
            .id_salt("controls_scroll")
            .max_height(rest_h)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .auto_shrink([false, false])
            .show(&mut ui, |ui| {
                // Use the scroll viewport width (already minus the bar gutter) so nothing clips.
                // Y2K cards carry a hard 3 px offset shadow and a 1 px dark edge; keep a right
                // gutter so the border, corner, and shadow end inside the viewport clip.
                let w = ui.available_width();
                let w = if skin.style == StyleId::Y2k { w - 8.0 } else { w };
                // Preset segmented control
                let (seg_rect, _) = ui.allocate_exact_size(Vec2::new(w, 38.0), Sense::hover());
                skin.surface(ui.painter(), seg_rect, 14.0, Surface::InsetBar);
                let pad = 4.0;
                let n = presets.len() as f32;
                let gp = 4.0;
                let bw = (w - pad * 2.0 - gp * (n - 1.0)) / n;
                for (i, preset) in presets.iter().enumerate() {
                    let br = Rect::from_min_size(
                        Pos2::new(seg_rect.min.x + pad + i as f32 * (bw + gp), seg_rect.min.y + pad),
                        Vec2::new(bw, 30.0),
                    );
                    let active = self.preset_id == preset.id;
                    let idle_preset = if skin.style == StyleId::Y2k { t.on_dark_body } else { t.ink_2 };
                    let resp = ui.interact(br, ui.id().with(("preset", &preset.id)), Sense::click());
                    let seg_r = if skin.style == StyleId::Y2k { 3.0 } else { 10.0 };
                    if active {
                        skin.surface(ui.painter(), br, seg_r, Surface::ChipOn);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(br, Rounding::same(seg_r), alpha(t.accent, 26));
                    }
                    paint::text_at(
                        ui.painter(),
                        br,
                        Align2::CENTER_CENTER,
                        &preset.label,
                        skin.font(Role::Semi, 10.5),
                        if active { t.on_dark } else { idle_preset },
                    );
                    if resp.has_focus() {
                        paint::focus_ring(ui.painter(), br, seg_r, skin.style, t.focus);
                    }
                    if resp.clicked() {
                        self.toggles = db.toggles_for_preset(&preset.id);
                        self.mark_dirty();
                    }
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                }
                ui.add_space(8.0);
                if let Some(preset) = db.preset(&self.preset_id) {
                    paint::text_block(
                        ui,
                        skin.font(Role::Body, 10.5),
                        t.muted,
                        &format!("{}: {}", preset.label, preset.blurb),
                        w,
                    );
                } else {
                    paint::text_block(
                        ui,
                        skin.font(Role::Body, 10.5),
                        t.muted,
                        &format!(
                            "Custom mix: {} of {} switches on. Tune it however you like.",
                            self.toggles.on_count(),
                            db.toggle_ids.len()
                        ),
                        w,
                    );
                }
                ui.add_space(12.0);

                // Directive tray from Mega Library
                if !self.directives.is_empty() {
                    let (frame, _, _) = skin.well_frame(t.r_md, 10.0);
                    frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        paint::text_block(
                            ui,
                            skin.font(Role::MonoBold, 7.5),
                            t.accent_deep,
                            "FROM THE MEGA LIBRARY",
                            ui.available_width(),
                        );
                        ui.add_space(4.0);
                        let mut remove: Option<String> = None;
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            for d in &self.directives {
                                if paint::button(ui, &skin, &d.title, Some(Icon::X), BtnKind::Chip, 24.0, 10.5).clicked() {
                                    remove = Some(d.id.clone());
                                }
                            }
                        });
                        if let Some(id) = remove {
                            self.directives.retain(|d| d.id != id);
                            self.mark_dirty();
                        }
                    });
                    ui.add_space(12.0);
                }

                // Groups + rows
                for group in &groups {
                    let (grect, _) = ui.allocate_exact_size(Vec2::new(w, 36.0), Sense::hover());
                    let gp = ui.painter();
                    let dot = Pos2::new(grect.min.x + 6.0, grect.center().y - 5.0);
                    if skin.style == StyleId::Y2k {
                        gp.rect_filled(Rect::from_center_size(dot, Vec2::splat(6.0)), Rounding::ZERO, t.accent);
                    } else {
                        gp.circle_filled(dot, 3.5, t.accent);
                    }
                    paint::text_at(
                        gp,
                        Rect::from_min_size(Pos2::new(grect.min.x + 16.0, grect.min.y + 2.0), Vec2::new(w - 16.0, 16.0)),
                        Align2::LEFT_CENTER,
                        &group.title,
                        skin.font(Role::Semi, 12.5),
                        t.ink,
                    );
                    paint::text_at(
                        gp,
                        Rect::from_min_size(Pos2::new(grect.min.x + 16.0, grect.min.y + 17.0), Vec2::new(w - 16.0, 14.0)),
                        Align2::LEFT_CENTER,
                        &group.blurb,
                        skin.font(Role::Body, 10.0),
                        t.muted,
                    );
                    ui.add_space(6.0);
                    for def in defs.iter().filter(|d| d.group == group.id) {
                        self.toggle_row(ui, &skin, def, w);
                        ui.add_space(6.0);
                    }
                    ui.add_space(8.0);
                }

                self.always_on_card(ui, &skin, w);
                // Trailing space taller than the fade, so the last card scrolls fully clear of it.
                ui.add_space(56.0);
            });
        // Bottom fade: the list continues below the fold, so the cut row fades into the pane fill.
        const FADE_H: f32 = 48.0;
        let fade_w = (w - 12.0).max(0.0);
        let fade_c = match skin.style {
            StyleId::Y2k => rgb(171, 179, 190),
            StyleId::McBling => rgb(255, 227, 242),
            StyleId::Aero => rgb(170, 216, 235),
            _ => t.panel,
        };
        for i in 0..16 {
            let k = (i as f32 + 1.0) / 16.0;
            let y0 = list_top + rest_h - FADE_H + i as f32 * (FADE_H / 16.0);
            p.rect_filled(
                Rect::from_min_max(Pos2::new(inner.min.x, y0), Pos2::new(inner.min.x + fade_w, y0 + FADE_H / 16.0 + 0.1)),
                Rounding::ZERO,
                alpha(fade_c, (k * k * 252.0) as u8),
            );
        }
    }

    fn toggle_row(&mut self, ui: &mut Ui, skin: &Skin, def: &ToggleDef, width: f32) {
        let t = &skin.theme;
        let on = self.toggles.get(&def.id);
        let locked = def.id == "commit" && self.toggles.push;
        let desc = if locked {
            "Included while Push to main is on. Turn that off to change this."
        } else {
            def.description.as_str()
        };
        let pad = 10.0;
        let sw_pad = 14.0;
        let icon_w = 34.0;
        let gap = 10.0;
        let sw_w = 46.0;
        let desc_w = (width - pad - sw_pad - icon_w - gap - sw_w - 8.0).max(60.0);
        let desc_color = if locked { alpha(t.muted, 170) } else { t.muted };
        let desc_g = ui.painter().layout(desc.to_owned(), skin.font(Role::Body, 10.0), desc_color, desc_w);
        let text_h = 17.0 + 2.0 + desc_g.size().y;
        let row_h = (text_h + 18.0).max(50.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::hover());
        let resp = ui.interact(
            rect,
            ui.id().with(("toggle_row", def.id.clone())),
            if locked { Sense::hover() } else { Sense::click() },
        );
        let p = ui.painter();
        skin.surface(p, rect, t.r_md, Surface::Card);

        // Icon square
        let isq = Rect::from_min_size(Pos2::new(rect.min.x + pad, rect.center().y - icon_w * 0.5), Vec2::splat(icon_w));
        if on {
            let dark_r = if skin.style == StyleId::Y2k { 4.0 } else { 10.0 };
            p.rect_filled(isq, Rounding::same(dark_r), t.dark);
            match skin.style {
                StyleId::McBling => {
                    p.rect_stroke(isq, Rounding::same(dark_r), Stroke::new(1.4_f32, t.red));
                }
                StyleId::Aero => {
                    p.rect_stroke(isq, Rounding::same(dark_r), Stroke::new(1.0_f32, alpha(Color32::WHITE, 110)));
                }
                _ => {}
            }
            icons::paint(p, toggle_icon(&def.id), isq.shrink(9.0), t.accent_hi, 1.7);
        } else {
            skin.surface(p, isq, 10.0, Surface::InsetBar);
            icons::paint(p, toggle_icon(&def.id), isq.shrink(9.0), t.muted, 1.6);
        }

        let tx = isq.max.x + gap;
        let label_color = if locked { alpha(t.ink, 120) } else { t.ink };
        paint::text_at(
            p,
            Rect::from_min_size(Pos2::new(tx, rect.min.y + pad), Vec2::new(desc_w, 17.0)),
            Align2::LEFT_CENTER,
            &def.label,
            skin.font(Role::Semi, 12.0),
            label_color,
        );
        p.galley(Pos2::new(tx, rect.min.y + pad + 19.0), desc_g, desc_color);
        if resp.has_focus() {
            paint::focus_ring(p, rect, t.r_md, skin.style, t.focus);
        }

        // Switch
        let sw_rect = Rect::from_min_size(Pos2::new(rect.max.x - sw_pad - sw_w, rect.center().y - 13.0), Vec2::new(sw_w, 26.0));
        let mut sw_ui = child_ui(ui, sw_rect);
        let sw = paint::switch(&mut sw_ui, skin, on);
        if !locked && (resp.clicked() || sw.clicked()) {
            self.toggles.flip(&def.id);
            self.mark_dirty();
        }
        if resp.hovered() && !locked {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
    }

    fn always_on_card(&mut self, ui: &mut Ui, skin: &Skin, width: f32) {
        let t = &skin.theme;
        let pad = 14.0;
        let text_w = (width - pad * 2.0 - 16.0).max(80.0);
        let items = &self.db.locked_controls;
        let title_font = skin.font(Role::Semi, 11.5);
        let detail_font = skin.font(Role::Body, 10.0);
        let mut galleys = Vec::new();
        let mut total = pad + 24.0;
        for item in items {
            let g1 = ui.painter().layout(item.title.clone(), title_font.clone(), t.on_dark, text_w);
            let g2 = ui.painter().layout(item.detail.clone(), detail_font.clone(), t.on_dark_muted, text_w);
            total += g1.size().y + 1.0 + g2.size().y + 8.0;
            galleys.push((g1, g2));
        }
        total += pad - 4.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, total), Sense::hover());
        let p = ui.painter();
        skin.surface(p, rect, t.r_lg, Surface::Dark);
        icons::paint(
            p,
            Icon::Lock,
            Rect::from_min_size(Pos2::new(rect.min.x + pad, rect.min.y + pad - 2.0), Vec2::splat(13.0)),
            t.accent_hi,
            1.6,
        );
        paint::text_at(
            p,
            Rect::from_min_size(Pos2::new(rect.min.x + pad + 19.0, rect.min.y + pad - 2.0), Vec2::new(180.0, 14.0)),
            Align2::LEFT_CENTER,
            "ALWAYS ON",
            skin.font(Role::MonoBold, 8.0),
            t.accent_hi,
        );
        let mut y = rect.min.y + pad + 24.0;
        for (g1, g2) in galleys {
            p.circle_filled(Pos2::new(rect.min.x + pad + 3.0, y + 7.0), 2.5, t.accent_hi);
            let h1 = g1.size().y;
            p.galley(Pos2::new(rect.min.x + pad + 14.0, y), g1, t.on_dark);
            let y2 = y + h1 + 1.0;
            let h2 = g2.size().y;
            p.galley(Pos2::new(rect.min.x + pad + 14.0, y2), g2, t.on_dark_muted);
            y = y2 + h2 + 8.0;
        }
    }
}
