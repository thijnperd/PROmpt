//! Mega Library view: searchable, filterable habits and templates in app cards.

use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, Layout, Margin, Pos2, Rect, Rounding, ScrollArea, Sense,
    Stroke, TextEdit, Ui, Vec2,
};
use egui::text::LayoutJob;

use crate::app::{child_ui, child_ui_layout, open_url, App, LibTab, View};
use crate::data::{short_org, CustomDirective, Habit, Template};
use crate::fonts::Role;
use crate::icons::{self, Icon};
use crate::paint::{self, alpha, rgb, BtnKind, Skin, Surface};
use crate::theme::StyleId;

/// Search well shared by the Mega Library and Sources toolbars.
pub(super) fn search_well(ui: &mut Ui, skin: &Skin, rect: Rect, query: &mut String, hint: &str) {
    let t = &skin.theme;
    let p = ui.painter().clone();
    skin.surface(&p, rect, t.r_md, Surface::Well);
    let (text_color, hint_color) = match skin.style {
        StyleId::Y2k => (t.on_dark, alpha(t.on_dark_muted, 185)),
        StyleId::McBling => (t.ink, egui::Color32::from_rgb(196, 120, 158)),
        StyleId::Aero => (t.ink, egui::Color32::from_rgb(92, 128, 148)),
        StyleId::Neu => (t.ink, egui::Color32::from_rgb(107, 113, 124)),
    };
    let icon_color = if skin.style == StyleId::Y2k { t.accent_hi } else { t.muted };
    icons::paint(
        &p,
        Icon::Search,
        Rect::from_center_size(Pos2::new(rect.min.x + 17.0, rect.center().y), Vec2::splat(14.0)),
        icon_color,
        1.5,
    );
    let edit_rect = Rect::from_min_max(Pos2::new(rect.min.x + 31.0, rect.min.y + 2.0), Pos2::new(rect.max.x - 8.0, rect.max.y - 2.0));
    let mut eui = child_ui(ui, edit_rect);
    let font = skin.font(Role::Body, 12.0);
    eui.add(
        TextEdit::singleline(query)
            .frame(false)
            .font(font.clone())
            .text_color(text_color)
            .hint_text(egui::RichText::new(hint).color(hint_color).font(font))
            .desired_width(f32::INFINITY)
            .margin(Margin::same(0.0))
            .vertical_align(Align::Center),
    );
}

/// Paints several styled runs as one centered line inside `rect`.
fn rich_center(p: &egui::Painter, ui: &Ui, rect: Rect, parts: &[(egui::FontId, Color32, String)]) {
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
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
    let pos = Align2::CENTER_CENTER.align_size_within_rect(galley.size(), rect).min;
    p.galley(pos, galley, Color32::WHITE);
}

impl App {

    pub(super) fn tab_segment(&mut self, ui: &mut Ui, skin: &Skin, rect: Rect, items: &[(&str, usize, bool)], clicked: &mut Option<usize>) {
        let t = &skin.theme;
        let p = ui.painter().clone();
        let pad = 3.0;
        let n = items.len() as f32;
        let bw = (rect.width() - pad * 2.0 - (n - 1.0) * pad) / n;
        let radius = if skin.style == StyleId::Y2k { 5.0 } else { 12.0 };
        skin.surface(&p, rect, radius + 2.0, Surface::InsetBar);
        for (i, (label, count, active)) in items.iter().enumerate() {
            let br = Rect::from_min_size(
                Pos2::new(rect.min.x + pad + i as f32 * (bw + pad), rect.min.y + pad),
                Vec2::new(bw, rect.height() - pad * 2.0),
            );
            let resp = ui.interact(br, ui.id().with(("seg", rect.min.x as i32, i)), Sense::click());
            let seg_r = if radius > 8.0 { radius - 2.0 } else { 3.0 };
            if *active {
                skin.surface(&p, br, seg_r, Surface::ChipOn);
            } else if resp.hovered() {
                p.rect_filled(br, Rounding::same(seg_r), alpha(t.accent, 24));
            }
            let (idle_fg, idle_count) = if skin.style == StyleId::Y2k { (t.on_dark_body, t.on_dark_muted) } else { (t.ink_2, t.muted) };
            let fg = if *active { t.on_dark } else { idle_fg };
            let count_fg = if *active { alpha(t.on_dark, 190) } else { idle_count };
            rich_center(
                &p,
                ui,
                br,
                &[
                    (skin.font(Role::Semi, 11.5), fg, format!("{label} ")),
                    (skin.font(Role::Mono, 8.0), count_fg, format!("{count}")),
                ],
            );
            if resp.has_focus() {
                paint::focus_ring(&p, br, seg_r, skin.style, t.focus);
            }
            if resp.clicked() {
                *clicked = Some(i);
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
        }
    }

    pub(super) fn library_view(&mut self, ui: &mut Ui) {
        let skin = self.skin();
        let t = &skin.theme;
        let area = ui.max_rect();
        let p = ui.painter().clone();
        let w = area.width();

        // Toolbar panel
        let tb_h = 112.0;
        let tb = Rect::from_min_size(area.min, Vec2::new(w, tb_h));
        skin.surface(&p, tb, t.r_xl, Surface::Panel);
        let inner = tb.shrink2(Vec2::new(16.0, 12.0));
        let mut tui = child_ui(ui, inner);
        let tw = tui.available_width();

        // Row 1: tabs, search, open forge
        let (r1, _) = tui.allocate_exact_size(Vec2::new(tw, 34.0), Sense::hover());
        let seg_w = 232.0;
        let seg = Rect::from_min_size(r1.min, Vec2::new(seg_w, 34.0));
        let mut tab_click = None;
        self.tab_segment(
            &mut tui,
            &skin,
            seg,
            &[
                ("Habits", self.db.habits.len(), self.lib_tab == LibTab::Habits),
                ("Templates", self.db.templates.len(), self.lib_tab == LibTab::Templates),
            ],
            &mut tab_click,
        );
        if let Some(i) = tab_click {
            self.lib_tab = if i == 0 { LibTab::Habits } else { LibTab::Templates };
            self.lib_category = "All".into();
        }

        let mut open_left: Option<f32> = None;
        if !self.directives.is_empty() {
            let mut rui = child_ui_layout(&mut tui, r1, Layout::right_to_left(Align::Center));
            let label = format!("Open Forge · {}", self.directives.len());
            let resp = paint::button(&mut rui, &skin, &label, Some(Icon::Prompt), BtnKind::Dark, 34.0, 11.5);
            open_left = Some(resp.rect.min.x - 10.0);
            if resp.clicked() {
                self.view = View::Forge;
            }
        }

        let search_right = open_left.unwrap_or(r1.max.x);
        let search = Rect::from_min_max(Pos2::new(seg.max.x + 10.0, r1.min.y), Pos2::new(search_right, r1.max.y));
        let hint = match self.lib_tab {
            LibTab::Habits => "Search 46 habits: citations, TDD, security, planning...",
            LibTab::Templates => "Search 20 templates: landing page, bug fix, research brief...",
        };
        search_well(&mut tui, &skin, search, &mut self.lib_query, hint);
        tui.add_space(8.0);

        // Row 2: category chips
        let categories: Vec<String> = match self.lib_tab {
            LibTab::Habits => self.db.habit_categories.clone(),
            LibTab::Templates => self.db.template_categories.clone(),
        };
        let current_cat = self.lib_category.clone();
        let mut picked_cat: Option<String> = None;
        tui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            for cat in categories.iter() {
                let active = *cat == current_cat;
                let kind = if active { BtnKind::ChipOn } else { BtnKind::Chip };
                if paint::button(ui, &skin, cat, None, kind, 26.0, 10.5).clicked() {
                    picked_cat = Some(cat.clone());
                }
            }
        });
        if let Some(cat) = picked_cat {
            self.lib_category = cat;
        }
        tui.add_space(5.0);

        // Filter
        let q = self.lib_query.trim().to_lowercase();
        let cat = self.lib_category.clone();

        let (result_line, habits_filtered, templates_filtered): (String, Vec<Habit>, Vec<Template>) = match self.lib_tab {
            LibTab::Habits => {
                let list: Vec<Habit> = self
                    .db
                    .habits
                    .iter()
                    .filter(|h| {
                        let cat_ok = cat == "All" || h.category == cat;
                        if !cat_ok {
                            return false;
                        }
                        if q.is_empty() {
                            return true;
                        }
                        let mut hay = format!("{} {} {} {} {}", h.title, h.category, h.summary, h.when_to_use, h.directive).to_lowercase();
                        for src in self.db.habit_sources(h) {
                            hay.push(' ');
                            hay.push_str(&src.org.to_lowercase());
                            hay.push(' ');
                            hay.push_str(&short_org(&src.org).to_lowercase());
                        }
                        hay.contains(&q)
                    })
                    .cloned()
                    .collect();
                let line = if list.is_empty() {
                    "NO HABITS MATCH. TRY ANOTHER WORD OR PICK ALL.".to_string()
                } else {
                    format!("SHOWING {} OF {} HABITS", list.len(), self.db.habits.len())
                };
                (line, list, Vec::new())
            }
            LibTab::Templates => {
                let list: Vec<Template> = self
                    .db
                    .templates
                    .iter()
                    .filter(|tp| {
                        let cat_ok = cat == "All" || tp.category == cat;
                        if !cat_ok {
                            return false;
                        }
                        if q.is_empty() {
                            return true;
                        }
                        let preset_label = self.db.preset(&tp.preset).map(|pr| pr.label.clone()).unwrap_or_default();
                        let hay = format!("{} {} {} {} {}", tp.title, tp.category, tp.blurb, tp.raw, preset_label).to_lowercase();
                        hay.contains(&q)
                    })
                    .cloned()
                    .collect();
                let line = if list.is_empty() {
                    "NO TEMPLATES MATCH. TRY ANOTHER WORD OR PICK ALL.".to_string()
                } else {
                    format!("SHOWING {} OF {} TEMPLATES", list.len(), self.db.templates.len())
                };
                (line, Vec::new(), list)
            }
        };
        let res_top = tui.cursor().top();
        paint::text_block(&mut tui, skin.font(Role::Mono, 7.5), t.muted, &result_line, tw);
        if skin.style == StyleId::McBling {
            // Sticker count chip with a heart, sitting on the result row.
            let label = format!("{} habits · {} templates", self.db.habits.len(), self.db.templates.len());
            let font = skin.font(Role::Semi, 9.5);
            let lw = paint::text_width(&tui, font.clone(), &label);
            let cw = lw + 34.0;
            let chip = Rect::from_min_size(Pos2::new(inner.max.x - cw - 10.0, res_top - 5.0), Vec2::new(cw, 19.0));
            p.rect_filled(chip, Rounding::same(9.5), rgb(255, 232, 246));
            p.rect_stroke(chip, Rounding::same(9.5), Stroke::new(1.2_f32, alpha(t.accent, 190)));
            icons::paint(
                &p,
                Icon::Heart,
                Rect::from_center_size(Pos2::new(chip.min.x + 13.0, chip.center().y), Vec2::splat(11.0)),
                t.accent,
                1.7,
            );
            paint::text_at(
                &p,
                Rect::from_min_size(Pos2::new(chip.min.x + 22.0, chip.min.y), Vec2::new(lw + 4.0, 19.0)),
                Align2::LEFT_CENTER,
                &label,
                font,
                t.accent_deep,
            );
        }

        // Cards sit inside a content pane, so the scroll bar stays inside the pane edge.
        let pane = Rect::from_min_max(Pos2::new(area.min.x, tb.max.y + 12.0), area.max);
        skin.surface(&p, pane, t.r_xl, Surface::Panel);
        let pin = pane.shrink2(Vec2::new(16.0, 16.0));
        let mut cui = child_ui(ui, pin);
        cui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
        ScrollArea::vertical()
            .id_salt("library_scroll")
            .max_height(pin.height())
            .auto_shrink([false, false])
            .show(&mut cui, |ui| {
                // Use the scroll viewport width (already minus the bar gutter) so nothing clips.
                // Y2K cards carry a hard offset shadow and a dark edge; keep a right gutter.
                let cw = ui.available_width();
                let cw = if skin.style == StyleId::Y2k { cw - 8.0 } else { cw };
                ui.set_max_width(cw);
                let is_empty = match self.lib_tab {
                    LibTab::Habits => habits_filtered.is_empty(),
                    LibTab::Templates => templates_filtered.is_empty(),
                };
                if is_empty {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(cw, 150.0), Sense::hover());
                    skin.surface(ui.painter(), rect, t.r_xl, Surface::Panel);
                    paint::text_at(
                        ui.painter(),
                        Rect::from_center_size(rect.center() - Vec2::new(0.0, 14.0), Vec2::new(cw - 40.0, 24.0)),
                        Align2::CENTER_CENTER,
                        "Nothing matches that search",
                        skin.font(Role::Display, 18.0),
                        t.ink,
                    );
                    paint::text_at(
                        ui.painter(),
                        Rect::from_center_size(rect.center() + Vec2::new(0.0, 14.0), Vec2::new(cw - 40.0, 20.0)),
                        Align2::CENTER_CENTER,
                        "Clear the search or pick All to see everything again.",
                        skin.font(Role::Body, 11.0),
                        t.muted,
                    );
                    return;
                }
                if cw >= 720.0 {
                    ui.columns(2, |cols| {
                        for col in cols.iter_mut() {
                            col.spacing_mut().item_spacing = Vec2::new(0.0, 12.0);
                        }
                        match self.lib_tab {
                            LibTab::Habits => {
                                for (i, h) in habits_filtered.iter().enumerate() {
                                    self.habit_card(&mut cols[i % 2], &skin, h);
                                }
                            }
                            LibTab::Templates => {
                                for (i, tp) in templates_filtered.iter().enumerate() {
                                    self.template_card(&mut cols[i % 2], &skin, tp);
                                }
                            }
                        }
                    });
                } else {
                    match self.lib_tab {
                        LibTab::Habits => {
                            for (i, h) in habits_filtered.iter().enumerate() {
                                if i > 0 {
                                    ui.add_space(12.0);
                                }
                                self.habit_card(ui, &skin, h);
                            }
                        }
                        LibTab::Templates => {
                            for (i, tp) in templates_filtered.iter().enumerate() {
                                if i > 0 {
                                    ui.add_space(12.0);
                                }
                                self.template_card(ui, &skin, tp);
                            }
                        }
                    }
                }
                // Trailing space taller than the fade, so the last card scrolls fully clear of it.
                ui.add_space(56.0);
            });
        // Bottom fade: the grid continues below the fold, so the cut row fades into the pane fill.
        paint::list_fade(&p, pin.min.x, (pin.width() - 12.0).max(0.0), pin.max.y, paint::pane_fade_color(&skin));
    }

    fn habit_card(&mut self, ui: &mut Ui, skin: &Skin, habit: &Habit) {
        let t = &skin.theme;
        let added = self.directives.iter().any(|d| d.id == habit.id);
        let sources: Vec<(String, String)> = self
            .db
            .habit_sources(habit)
            .into_iter()
            .map(|s| (short_org(&s.org).to_string(), s.url.clone()))
            .collect();
        let frame = skin.card_frame(t.r_lg, 16.0);
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            let w = ui.available_width();
            let (top, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
            let p = ui.painter().clone();

            let cat = habit.category.to_uppercase();
            let tag_font = skin.font(Role::MonoBold, 7.5);
            let cw = paint::text_width(ui, tag_font.clone(), &cat) + 16.0;
            let tag = Rect::from_min_size(Pos2::new(top.min.x, top.center().y - 9.0), Vec2::new(cw, 18.0));
            let tag_r = if skin.style == StyleId::Y2k { 3.0 } else { 9.0 };
            p.rect_filled(tag, Rounding::same(tag_r), alpha(t.accent, 30));
            p.rect_stroke(tag, Rounding::same(tag_r), Stroke::new(1.0_f32, alpha(t.accent, 105)));
            paint::text_at(&p, tag, Align2::CENTER_CENTER, &cat, tag_font, t.accent_deep);

            let mut rui = child_ui_layout(ui, top, Layout::right_to_left(Align::Center));
            let (label, icon, kind) = if added {
                ("Added", Some(Icon::Check), BtnKind::Soft)
            } else {
                ("Add to prompt", Some(Icon::Plus), BtnKind::Dark)
            };
            if paint::button(&mut rui, skin, label, icon, kind, 26.0, 10.5).clicked() {
                if added {
                    self.directives.retain(|d| d.id != habit.id);
                    self.toast(format!("Removed “{}” from the forged prompt", habit.title));
                } else {
                    self.directives.push(CustomDirective {
                        id: habit.id.clone(),
                        title: habit.title.clone(),
                        snippet: habit.directive.clone(),
                    });
                    self.toast(format!("Added “{}” — it now shapes the forged prompt", habit.title));
                }
                self.mark_dirty();
            }

            ui.add_space(8.0);
            paint::display_title(ui, skin, &habit.title, 15.5, t.ink, w);
            ui.add_space(4.0);
            paint::text_block(ui, skin.font(Role::Body, 11.5), t.ink_2, &habit.summary, w);
            ui.add_space(6.0);
            paint::rich_block(
                ui,
                &[
                    (skin.font(Role::Bold, 10.5), t.ink, "Use when: ".to_string()),
                    (skin.font(Role::Body, 10.5), t.muted, habit.when_to_use.clone()),
                ],
                w,
            );
            ui.add_space(10.0);

            let (wframe, label_c, text_c) = skin.well_frame(t.r_md, 10.0);
            wframe.show(ui, |ui| {
                ui.set_width(ui.available_width());
                let iw = ui.available_width();
                paint::text_block(ui, skin.font(Role::MonoBold, 7.5), label_c, "ADDS THIS LINE", iw);
                ui.add_space(4.0);
                paint::text_block(ui, skin.font(Role::Code, 10.0), text_c, &habit.directive, iw);
            });
            ui.add_space(10.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                if !sources.is_empty() {
                    paint::text_block(ui, skin.font(Role::Mono, 7.5), t.muted, "SOURCES", 54.0);
                }
                for (label, url) in &sources {
                    if paint::button(ui, skin, label, Some(Icon::External), BtnKind::Soft, 24.0, 9.0).clicked() {
                        open_url(url);
                    }
                }
            });
        });
    }

    fn template_card(&mut self, ui: &mut Ui, skin: &Skin, template: &Template) {
        let t = &skin.theme;
        let preset_label = self.db.preset(&template.preset).map(|pr| pr.label.clone()).unwrap_or_else(|| "Smart default".into());
        let frame = skin.card_frame(t.r_lg, 16.0);
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            let w = ui.available_width();
            let (top, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
            let p = ui.painter().clone();

            let cat = template.category.to_uppercase();
            let tag_font = skin.font(Role::MonoBold, 7.5);
            let cw = paint::text_width(ui, tag_font.clone(), &cat) + 16.0;
            let tag = Rect::from_min_size(Pos2::new(top.min.x, top.center().y - 9.0), Vec2::new(cw, 18.0));
            let tag_r = if skin.style == StyleId::Y2k { 3.0 } else { 9.0 };
            p.rect_filled(tag, Rounding::same(tag_r), alpha(t.accent, 30));
            p.rect_stroke(tag, Rounding::same(tag_r), Stroke::new(1.0_f32, alpha(t.accent, 105)));
            paint::text_at(&p, tag, Align2::CENTER_CENTER, &cat, tag_font, t.accent_deep);

            let mut rui = child_ui_layout(ui, top, Layout::right_to_left(Align::Center));
            if paint::button(&mut rui, skin, "Use template", Some(Icon::ArrowUp), BtnKind::Dark, 26.0, 10.5).clicked() {
                self.raw = template.raw.clone();
                self.toggles = self.db.toggles_for_preset(&template.preset);
                self.directives.clear();
                self.view = View::Forge;
                self.mark_dirty();
                self.toast(format!("Loaded “{}” into the Forge", template.title));
            }

            ui.add_space(8.0);
            paint::display_title(ui, skin, &template.title, 15.5, t.ink, w);
            ui.add_space(4.0);
            paint::text_block(ui, skin.font(Role::Body, 11.5), t.ink_2, &template.blurb, w);
            ui.add_space(10.0);

            let (wframe, label_c, text_c) = skin.well_frame(t.r_md, 10.0);
            wframe.show(ui, |ui| {
                ui.set_width(ui.available_width());
                let iw = ui.available_width();
                paint::text_block(ui, skin.font(Role::MonoBold, 7.5), label_c, "RAW PROMPT", iw);
                ui.add_space(4.0);
                ScrollArea::vertical()
                    .id_salt(("template_raw", &template.id))
                    .max_height(92.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        paint::text_block(ui, skin.font(Role::Code, 10.0), text_c, &template.raw, iw);
                    });
            });
            ui.add_space(8.0);
            paint::rich_block(
                ui,
                &[
                    (skin.font(Role::MonoBold, 7.5), t.muted, "SUGGESTED PRESET · ".to_string()),
                    (skin.font(Role::Mono, 8.5), t.accent_deep, preset_label.to_uppercase()),
                ],
                w,
            );
        });
    }
}
