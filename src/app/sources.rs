//! Sources view: research findings and the full source library.

use eframe::egui::{
    Align, Align2, CursorIcon, Layout, Pos2, Rect, Rounding, ScrollArea, Sense, Stroke, Ui, Vec2,
};

use crate::app::library::search_well;
use crate::app::{child_ui, child_ui_layout, open_url, App, SrcTab};
use crate::data::{short_org, Finding, Source};
use crate::fonts::Role;
use crate::icons::Icon;
use crate::paint::{self, alpha, BtnKind, Skin, Surface};
use crate::theme::StyleId;

impl App {
    pub(super) fn sources_view(&mut self, ui: &mut Ui) {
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

        // Row 1: tabs + search (search only for the Sources tab)
        let (r1, _) = tui.allocate_exact_size(Vec2::new(tw, 34.0), Sense::hover());
        let seg = Rect::from_min_size(r1.min, Vec2::new(232.0, 34.0));
        let mut tab_click = None;
        self.tab_segment(
            &mut tui,
            &skin,
            seg,
            &[
                ("Findings", self.db.findings.len(), self.src_tab == SrcTab::Findings),
                ("Sources", self.db.sources.len(), self.src_tab == SrcTab::Library),
            ],
            &mut tab_click,
        );
        if let Some(i) = tab_click {
            self.src_tab = if i == 0 { SrcTab::Findings } else { SrcTab::Library };
            self.src_category = "All".into();
        }
        if self.src_tab == SrcTab::Library {
            let search = Rect::from_min_max(Pos2::new(seg.max.x + 10.0, r1.min.y), r1.max);
            search_well(&mut tui, &skin, search, &mut self.src_query, "Search 47 sources: OpenAI, Anthropic, OWASP, Nielsen...");
        }
        tui.add_space(8.0);

        let mut result_line;
        let (findings_filtered, sources_filtered): (Vec<Finding>, Vec<Source>) = match self.src_tab {
            SrcTab::Findings => {
                // Row 2: quick links to the wider reading.
                let links = self.db.links.clone();
                tui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    for (label, url) in [
                        ("Widget study", links.asiri_url.clone()),
                        ("Research notes", links.research_url.clone()),
                        ("Prompting skill", links.prompting_skill_url.clone()),
                    ] {
                        if paint::button(ui, &skin, label, Some(Icon::External), BtnKind::Soft, 26.0, 10.5).clicked() {
                            open_url(&url);
                        }
                    }
                });
                tui.add_space(6.0);
                let count = self.db.findings.len();
                let checked = self.db.source_checked.to_uppercase();
                result_line = format!("{} FINDINGS DISTILLED FROM {} SOURCES · CHECKED {}", count, self.db.sources.len(), checked);
                (self.db.findings.clone(), Vec::new())
            }
            SrcTab::Library => {
                let categories = self.db.source_categories.clone();
                let current_cat = self.src_category.clone();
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
                    self.src_category = cat;
                }
                tui.add_space(5.0);
                let q = self.src_query.trim().to_lowercase();
                let cat = self.src_category.clone();
                let list: Vec<Source> = self
                    .db
                    .sources
                    .iter()
                    .filter(|s| {
                        let cat_ok = cat == "All" || s.category == cat;
                        if !cat_ok {
                            return false;
                        }
                        if q.is_empty() {
                            return true;
                        }
                        let hay = format!("{} {} {} {} {} {}", s.title, s.org, short_org(&s.org), s.year, s.category, s.summary).to_lowercase();
                        hay.contains(&q)
                    })
                    .cloned()
                    .collect();
                result_line = if list.is_empty() {
                    "NO SOURCES MATCH. TRY ANOTHER WORD OR PICK ALL.".to_string()
                } else {
                    format!("SHOWING {} OF {} SOURCES", list.len(), self.db.sources.len())
                };
                (Vec::new(), list)
            }
        };
        paint::text_block(&mut tui, skin.font(Role::Mono, 7.5), t.muted, &result_line, tw);

        // Cards sit inside a content pane, so the scroll bar stays inside the pane edge.
        let pane = Rect::from_min_max(Pos2::new(area.min.x, tb.max.y + 12.0), area.max);
        skin.surface(&p, pane, t.r_xl, Surface::Panel);
        let pin = pane.shrink2(Vec2::new(16.0, 16.0));
        let mut cui = child_ui(ui, pin);
        cui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
        ScrollArea::vertical()
            .id_salt("sources_scroll")
            .max_height(pin.height())
            .auto_shrink([false, false])
            .show(&mut cui, |ui| {
                // Use the scroll viewport width (already minus the bar gutter) so nothing clips.
                // Y2K cards carry a hard offset shadow and a dark edge; keep a right gutter.
                let cw = ui.available_width();
                let cw = if skin.style == StyleId::Y2k { cw - 8.0 } else { cw };
                ui.set_max_width(cw);
                match self.src_tab {
                    SrcTab::Findings => {
                        let max_w = cw.min(980.0);
                        for (i, f) in findings_filtered.iter().enumerate() {
                            if i > 0 {
                                ui.add_space(12.0);
                            }
                            ui.scope(|ui| {
                                ui.set_max_width(max_w);
                                self.finding_card(ui, &skin, i, f);
                            });
                        }
                        // Trailing space taller than the fade, so the last card scrolls clear of it.
                        ui.add_space(56.0);
                    }
                    SrcTab::Library => {
                        if sources_filtered.is_empty() {
                            let (rect, _) = ui.allocate_exact_size(Vec2::new(cw, 130.0), Sense::hover());
                            skin.surface(ui.painter(), rect, t.r_xl, Surface::Panel);
                            paint::text_at(
                                ui.painter(),
                                Rect::from_center_size(rect.center() - Vec2::new(0.0, 12.0), Vec2::new(cw - 40.0, 24.0)),
                                Align2::CENTER_CENTER,
                                "Nothing matches that search",
                                skin.font(Role::Display, 18.0),
                                t.ink,
                            );
                            paint::text_at(
                                ui.painter(),
                                Rect::from_center_size(rect.center() + Vec2::new(0.0, 12.0), Vec2::new(cw - 40.0, 20.0)),
                                Align2::CENTER_CENTER,
                                "Clear the search or pick All to see every source again.",
                                skin.font(Role::Body, 11.0),
                                t.muted,
                            );
                            return;
                        }
                        for (i, s) in sources_filtered.iter().enumerate() {
                            if i > 0 {
                                ui.add_space(10.0);
                            }
                            self.source_card(ui, &skin, s);
                        }
                        // Trailing space taller than the fade, so the last card scrolls clear of it.
                        ui.add_space(56.0);
                    }
                }
                let _ = &mut result_line;
            });
        // Bottom fade: the list continues below the fold, so the cut row fades into the pane fill.
        paint::list_fade(&p, pin.min.x, (pin.width() - 12.0).max(0.0), pin.max.y, paint::pane_fade_color(&skin));
    }

    fn finding_card(&mut self, ui: &mut Ui, skin: &Skin, index: usize, finding: &Finding) {
        let t = &skin.theme;
        let refs: Vec<(String, String)> = self
            .db
            .finding_sources(finding)
            .into_iter()
            .map(|s| (short_org(&s.org).to_string(), s.url.clone()))
            .collect();
        let frame = skin.dark_frame(t.r_lg, 18.0);
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            let w = ui.available_width();
            let (top, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
            let p = ui.painter().clone();

            let num = format!("{:02}", index + 1);
            let nf = skin.font(Role::MonoBold, 9.0);
            paint::text_at(
                &p,
                Rect::from_min_size(top.min, Vec2::new(40.0, 26.0)),
                Align2::LEFT_CENTER,
                &num,
                nf,
                t.accent_hi,
            );
            p.line_segment(
                [Pos2::new(top.min.x + 28.0, top.center().y), Pos2::new(top.min.x + 46.0, top.center().y)],
                Stroke::new(1.5_f32, alpha(t.accent_hi, 150)),
            );
            if finding.wide {
                let label = "CORE FINDING";
                let bw = paint::text_width(ui, skin.font(Role::Mono, 7.5), label) + 18.0;
                let badge = Rect::from_min_size(Pos2::new(top.max.x - bw, top.center().y - 10.0), Vec2::new(bw, 20.0));
                let br = if skin.style == StyleId::Y2k { 3.0 } else { 10.0 };
                p.rect_filled(badge, Rounding::same(br), alpha(t.accent_hi, 30));
                p.rect_stroke(badge, Rounding::same(br), Stroke::new(1.0_f32, alpha(t.accent_hi, 150)));
                paint::text_at(&p, badge, Align2::CENTER_CENTER, label, skin.font(Role::Mono, 7.5), t.accent_hi);
            }
            ui.add_space(4.0);
            paint::display_title(ui, skin, &finding.title, 16.5, t.on_dark, w);
            ui.add_space(6.0);
            paint::text_block(ui, skin.font(Role::Body, 11.5), t.on_dark_body, &finding.body, w);
            if !refs.is_empty() {
                ui.add_space(12.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    paint::text_block(ui, skin.font(Role::Mono, 7.5), t.on_dark_muted, "SOURCES", 54.0);
                    for (label, url) in &refs {
                        if paint::button(ui, skin, label, Some(Icon::External), BtnKind::Dark, 24.0, 9.0).clicked() {
                            open_url(url);
                        }
                    }
                });
            }
        });
    }

    fn source_card(&mut self, ui: &mut Ui, skin: &Skin, source: &Source) {
        let t = &skin.theme;
        let frame = skin.card_frame(t.r_lg, 16.0);
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            let w = ui.available_width();
            let (top, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
            let p = ui.painter().clone();

            let org = short_org(&source.org);
            let org_w = paint::text_width(ui, skin.font(Role::Semi, 11.5), org);
            paint::text_at(
                &p,
                Rect::from_min_size(top.min, Vec2::new((w - 100.0).max(60.0), 26.0)),
                Align2::LEFT_CENTER,
                org,
                skin.font(Role::Semi, 11.5),
                t.ink,
            );
            let year = source.year.to_uppercase();
            let yw = paint::text_width(ui, skin.font(Role::Mono, 7.5), &year) + 16.0;
            let yp = Rect::from_min_size(Pos2::new(top.min.x + org_w + 9.0, top.center().y - 9.0), Vec2::new(yw, 18.0));
            p.rect_filled(yp, Rounding::same(if skin.style == StyleId::Y2k { 3.0 } else { 9.0 }), alpha(t.muted, 34));
            paint::text_at(&p, yp, Align2::CENTER_CENTER, &year, skin.font(Role::Mono, 7.5), t.ink_2);

            let mut rui = child_ui_layout(ui, top, Layout::right_to_left(Align::Center));
            if paint::button(&mut rui, skin, "Open", Some(Icon::External), BtnKind::Soft, 24.0, 10.0).clicked() {
                open_url(&source.url);
            }
            ui.add_space(4.0);
            let tr = paint::display_title(ui, skin, &source.title, 14.5, t.ink, w);
            let click = ui.interact(tr.rect, ui.id().with(("src_title", &source.id)), Sense::click());
            if click.has_focus() {
                paint::focus_ring(&p, tr.rect, 6.0, skin.style, t.focus);
            }
            if click.clicked() {
                open_url(&source.url);
            }
            if click.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            ui.add_space(6.0);
            let (wframe, label_c, text_c) = skin.well_frame(t.r_md, 10.0);
            wframe.show(ui, |ui| {
                ui.set_width(ui.available_width());
                let iw = ui.available_width();
                paint::text_block(ui, skin.font(Role::MonoBold, 7.5), label_c, "TAKEAWAY", iw);
                ui.add_space(3.0);
                paint::text_block(ui, skin.font(Role::Semi, 11.0), text_c, &source.takeaway, iw);
            });
            ui.add_space(8.0);
            paint::rich_block(
                ui,
                &[
                    (skin.font(Role::MonoBold, 7.5), t.muted, format!("{} · ", source.category.to_uppercase())),
                    (skin.font(Role::Body, 10.5), t.muted, source.summary.clone()),
                ],
                w,
            );
        });
    }
}
