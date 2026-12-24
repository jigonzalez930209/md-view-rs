//! The floating find and replace overlay.

use crisol::egui;
use crisol::egui::Key;

use crate::Editor;

impl Editor {
    /// Draw the floating find/replace overlay inside the editor pane.
    pub(crate) fn show_find_overlay(&mut self, ui: &mut egui::Ui, anchor: egui::Rect) {
        if !self.find.open {
            return;
        }
        let ctx = ui.ctx().clone();
        let label = |source: &str| crate::widget_label(&ctx, source);
        let mut close = false;
        let mut changed = false;
        let anchor = if anchor == egui::Rect::NOTHING {
            ui.max_rect()
        } else {
            anchor
        };
        let width = (anchor.width() - 16.0).clamp(300.0, 460.0);
        let position = egui::pos2(
            (anchor.right() - width - 8.0).max(anchor.left() + 8.0),
            anchor.top() + 6.0,
        );
        egui::Area::new(egui::Id::unique(("mdview_find_overlay", self.identity)))
            .order(egui::Order::Foreground)
            .fixed_pos(position)
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(ui.visuals().window_fill)
                    .stroke(egui::Stroke::new(1.0, ui.visuals().window_stroke.color))
                    .corner_radius(7)
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 5],
                        blur: 14,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(42),
                    })
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width(width - 18.0);
                        ui.horizontal(|ui| {
                            // Every control has a fixed width so the row is exactly the panel
                            // width: a wider row pushed the panel left (areas stay on screen),
                            // and the controls moved while typing as the result count changed.
                            ui.spacing_mut().item_spacing.x = 4.0;
                            if ui
                                .add(
                                    egui::Button::new(egui::RichText::new(if self.find.replace { "v" } else { ">" }))
                                        .frame(false),
                                )
                                .on_hover_text(label("Toggle replace"))
                                .clicked()
                            {
                                self.find.replace = !self.find.replace;
                            }
                            let query = crate::controls::text_field(
                                ui,
                                &mut self.find.query,
                                &label("Find"),
                                (width - 18.0 - FIND_ROW_FIXED).max(100.0),
                            );
                            if self.find.focus_query {
                                query.request_focus();
                                self.find.focus_query = false;
                            }
                            if query.changed() {
                                changed = true;
                            }
                            let f3 = query.has_focus() && ui.input(|input| input.key_pressed(Key::F3));
                            if crate::controls::submitted(ui, &query) || f3 {
                                if ui.input(|input| input.modifiers.shift) {
                                    self.find_previous();
                                } else {
                                    self.find_next();
                                }
                                // Keep typing in the find field: the next Enter finds the next
                                // match instead of inserting a line break in the document.
                                query.request_focus();
                            }
                            if toggle_chip(ui, "Aa", self.find.options.case_sensitive)
                                .on_hover_text(label("Match case"))
                                .clicked()
                            {
                                self.find.options.case_sensitive = !self.find.options.case_sensitive;
                                changed = true;
                            }
                            if toggle_chip(ui, "ab", self.find.options.whole_word)
                                .on_hover_text(label("Whole word"))
                                .clicked()
                            {
                                self.find.options.whole_word = !self.find.options.whole_word;
                                changed = true;
                            }
                            if toggle_chip(ui, ".*", self.find.options.regex)
                                .on_hover_text(label("Use regular expression"))
                                .clicked()
                            {
                                self.find.options.regex = !self.find.options.regex;
                                changed = true;
                            }
                            let (current, total) = self.match_position();
                            ui.add_sized(
                                [RESULT_LABEL_WIDTH, 21.0],
                                egui::Label::new(
                                    egui::RichText::new(if total == 0 {
                                        label("No results")
                                    } else if total == 1 {
                                        format!("1 {}", label("result"))
                                    } else {
                                        format!("{current} {} {total}", label("of"))
                                    })
                                    .small()
                                    .weak(),
                                )
                                .truncate(),
                            );
                            if small_icon_button(ui, "<", &label("Previous match")).clicked() {
                                self.find_previous();
                            }
                            if small_icon_button(ui, ">", &label("Next match")).clicked() {
                                self.find_next();
                            }
                            if small_icon_button(ui, "×", &label("Close")).clicked() {
                                close = true;
                            }
                        });
                        if self.find.replace {
                            ui.add_space(3.0);
                            ui.horizontal(|ui| {
                                let replacement = crate::controls::text_field(
                                    ui,
                                    &mut self.find.replacement,
                                    &label("Replace with"),
                                    230.0,
                                );
                                if self.find.focus_replace {
                                    replacement.request_focus();
                                    self.find.focus_replace = false;
                                }
                                if replacement.changed() {
                                    changed = true;
                                }
                                if crate::controls::submitted(ui, &replacement) {
                                    // Enter replaces the current match and moves to the next.
                                    self.replace_current();
                                    replacement.request_focus();
                                }
                                if small_text_button(ui, &label("Replace")).clicked() {
                                    self.replace_current();
                                }
                                if small_text_button(ui, &label("All")).clicked() {
                                    self.replace_all();
                                }
                            });
                        }
                    });
            });
        if ui.input(|input| input.key_pressed(Key::Escape)) {
            close = true;
        }
        if changed {
            self.recompute_matches();
        }
        if close {
            self.find.open = false;
            self.focus_requested = true;
        }
    }
}

/// Width of the match counter ("12 of 345"), fixed so the row never changes width.
const RESULT_LABEL_WIDTH: f32 = 74.0;
/// Width of everything in the find row except the query field: the replace toggle, three
/// option chips, the counter, three buttons, and the gaps between them.
const FIND_ROW_FIXED: f32 = 20.0 + 3.0 * 23.0 + RESULT_LABEL_WIDTH + 3.0 * 24.0 + 9.0 * 4.0;

fn toggle_chip(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(23.0, 21.0), egui::Sense::click());
    let fill = if active {
        ui.visuals().selection.bg_fill
    } else if response.hovered() {
        ui.visuals().widgets.hovered.weak_bg_fill
    } else {
        egui::Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, egui::CornerRadius::same(4), fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::monospace(10.5),
        if active {
            ui.visuals().selection.stroke.color
        } else {
            ui.visuals().text_color()
        },
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn small_icon_button(ui: &mut egui::Ui, label: &str, tooltip: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(4),
            ui.visuals().widgets.hovered.weak_bg_fill,
        );
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(14.0),
        ui.visuals().text_color(),
    );
    response
        .on_hover_text(tooltip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn small_text_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(egui::Button::new(egui::RichText::new(label).size(11.5)).min_size(egui::vec2(54.0, 24.0)))
}
