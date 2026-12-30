//! Settings modal: pick one of the four styles, toggle surface animation.

use eframe::egui::{self, Align, Align2, CursorIcon, Id, Layout, Pos2, Rect, Rounding, Sense, Stroke, Vec2};

use crate::app::{child_ui, child_ui_layout, App};
use crate::fonts::Role;
use crate::icons::Icon;
use crate::paint::{self, alpha, rgb, BtnKind, Surface};
use crate::theme::StyleId;

impl App {
    pub(super) fn settings_modal(&mut self, ctx: &egui::Context) {
        let skin = self.skin();
        let t = &skin.theme;
        let screen = ctx.screen_rect();

        // Dim layer: click outside the panel to close.
        egui::Area::new(Id::new("settings_dim"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense { click: true, drag: false, focusable: false });
                ui.painter().rect_filled(rect, Rounding::ZERO, alpha(rgb(6, 8, 12), 150));
                if resp.clicked() {
                    self.settings_open = false;
                }
            });
        if !self.settings_open {
            return;
        }

        let pw = 800.0_f32.min(screen.width() - 48.0);
        let ph = 620.0_f32.min(screen.height() - 48.0);
        egui::Area::new(Id::new("settings_panel"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                let (panel, _bg) = ui.allocate_exact_size(Vec2::new(pw, ph), Sense { click: true, drag: false, focusable: false });
                let p = ui.painter().clone();
                skin.surface(&p, panel, t.r_xl, Surface::Panel);
                if skin.style == StyleId::Aero {
                    // Keep the modal calm and readable over the live glass backdrop.
                    p.rect_filled(panel.shrink(1.0), skin.round((t.r_xl - 1.0).max(0.0)), alpha(rgb(232, 248, 253), 214));
                }
                let inner = panel.shrink2(Vec2::new(24.0, 20.0));
                let mut ui = child_ui(ui, inner);
                let w = inner.width();

                // Header row
                let (hrow, _) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::hover());
                paint::text_at(
                    &p,
                    Rect::from_min_size(hrow.min, Vec2::new(w - 100.0, 34.0)),
                    Align2::LEFT_CENTER,
                    "Settings",
                    skin.font(Role::Display, 22.0),
                    t.ink,
                );
                let mut rui = child_ui_layout(&mut ui, hrow, Layout::right_to_left(Align::Center));
                if paint::button(&mut rui, &skin, "Done", Some(Icon::Check), BtnKind::Primary, 32.0, 12.0).clicked() {
                    self.settings_open = false;
                }
                ui.add_space(6.0);
                paint::text_block(
                    &mut ui,
                    skin.font(Role::Body, 11.5),
                    t.muted,
                    "Appearance. Choose one style for the whole app. Changes apply at once and stay on this device.",
                    w,
                );
                ui.add_space(14.0);

                // Vertical plan: tiles fill the space between the intro and the motion row.
                // The motion row sits above a divider and a footer band with bottom padding.
                let footer_band_top = inner.max.y - 34.0;
                let motion_top = footer_band_top - 12.0 - 44.0;
                let tiles_top = ui.cursor().top();
                let gap = 12.0;
                let tile_w = (w - gap) / 2.0;
                let tile_h = ((motion_top - 12.0 - tiles_top - gap) / 2.0).max(110.0);
                let preview_h = (tile_h - 114.0).max(30.0);
                let x0 = inner.min.x;

                for row in 0..2 {
                    let row_top = tiles_top + row as f32 * (tile_h + gap);
                    for col in 0..2 {
                        let style = StyleId::ALL[row * 2 + col];
                        let tr = Rect::from_min_size(
                            Pos2::new(x0 + col as f32 * (tile_w + gap), row_top),
                            Vec2::new(tile_w, tile_h),
                        );
                        let meta = style.meta();
                        let is_sel = self.style == style;
                        let resp = ui.interact(tr, ui.id().with(("style_tile", style.key())), Sense::click());

                        skin.surface(&p, tr, 16.0, Surface::Card);
                        if skin.style == StyleId::Aero {
                            p.rect_filled(tr, skin.round(16.0), alpha(rgb(255, 255, 255), 150));
                        }
                        if is_sel {
                            p.rect_stroke(tr, Rounding::same(16.0), Stroke::new(2.5_f32, t.accent));
                            p.rect_stroke(tr.shrink(3.0), Rounding::same(13.0), Stroke::new(1.0_f32, alpha(t.accent, 90)));
                        } else if resp.hovered() {
                            // Hover is a soft lift, never a second outline: only the active card is outlined.
                            p.rect_filled(tr, Rounding::same(16.0), alpha(egui::Color32::WHITE, 26));
                        }
                        let preview = Rect::from_min_size(
                            Pos2::new(tr.min.x + 10.0, tr.min.y + 10.0),
                            Vec2::new(tile_w - 20.0, preview_h),
                        );
                        paint::preview_art(&p, preview, style, self.time);

                        let tx = tr.min.x + 12.0;
                        let tw = tile_w - 24.0;
                        let ty = preview.max.y + 8.0;
                        paint::text_at(
                            &p,
                            Rect::from_min_size(Pos2::new(tx, ty), Vec2::new(tw, 20.0)),
                            Align2::LEFT_CENTER,
                            meta.name,
                            skin.font(Role::Display, 14.5),
                            t.ink,
                        );
                        paint::text_at(
                            &p,
                            Rect::from_min_size(Pos2::new(tx, ty + 20.0), Vec2::new(tw, 14.0)),
                            Align2::LEFT_CENTER,
                            &meta.era.to_uppercase(),
                            skin.font(Role::Mono, 7.5),
                            t.accent_deep,
                        );
                        let blurb_g = p.layout(meta.blurb.to_owned(), skin.font(Role::Body, 10.5), t.muted, tw);
                        p.galley(Pos2::new(tx, ty + 36.0), blurb_g, t.muted);

                        if is_sel {
                            let label = "ACTIVE";
                            let bw = paint::text_width(&ui, skin.font(Role::MonoBold, 7.0), label) + 16.0;
                            let badge = Rect::from_min_size(Pos2::new(preview.max.x - bw - 6.0, preview.min.y + 6.0), Vec2::new(bw, 18.0));
                            skin.surface(&p, badge, 9.0, Surface::AccentPill);
                            paint::text_at(&p, badge, Align2::CENTER_CENTER, label, skin.font(Role::MonoBold, 7.0), t.accent_on);
                        }
                        if resp.has_focus() {
                            paint::focus_ring(&p, tr, 16.0, skin.style, t.focus);
                        }
                        if resp.clicked() {
                            self.set_style(style);
                            self.toast(format!("Style set to {}", meta.name));
                        }
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                    }
                }

                // Motion row
                let motion = Rect::from_min_size(Pos2::new(inner.min.x, motion_top), Vec2::new(w, 44.0));
                paint::text_at(
                    &p,
                    Rect::from_min_size(motion.min + Vec2::new(2.0, 1.0), Vec2::new(w - 80.0, 18.0)),
                    Align2::LEFT_CENTER,
                    "Animate surfaces",
                    skin.font(Role::Semi, 12.0),
                    t.ink,
                );
                paint::text_at(
                    &p,
                    Rect::from_min_size(motion.min + Vec2::new(2.0, 20.0), Vec2::new(w - 80.0, 18.0)),
                    Align2::LEFT_CENTER,
                    "Live metal and glass shaders move. Turn off for still surfaces and lower GPU use.",
                    skin.font(Role::Body, 10.5),
                    t.muted,
                );
                let sw_rect = Rect::from_min_size(Pos2::new(motion.max.x - 46.0, motion.center().y - 13.0), Vec2::new(46.0, 26.0));
                let mut sw_ui = child_ui(&mut ui, sw_rect);
                if paint::switch(&mut sw_ui, &skin, self.animate).clicked() {
                    self.animate = !self.animate;
                    self.mark_dirty();
                }

                // Footer band: hairline divider, then the version line with clear bottom padding.
                p.line_segment(
                    [
                        Pos2::new(inner.min.x + 2.0, footer_band_top),
                        Pos2::new(inner.max.x - 2.0, footer_band_top),
                    ],
                    Stroke::new(1.0_f32, alpha(t.muted, 80)),
                );
                let footer_y = footer_band_top + 9.0;
                paint::text_at(
                    &p,
                    Rect::from_min_size(Pos2::new(inner.min.x + 2.0, footer_y), Vec2::new(w - 4.0, 14.0)),
                    Align2::LEFT_CENTER,
                    &format!("PROMPT V{} · RUST + EGUI · ESC CLOSES · STATE IS SAVED ON THIS DEVICE", env!("CARGO_PKG_VERSION")),
                    skin.font(Role::Mono, 7.5),
                    t.muted,
                );
            });
    }
}
