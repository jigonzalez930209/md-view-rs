//! Crisp search popover.
//!
//! The document/workspace search model stays in the app; this module only paints it with
//! Crisp's popover, text field, navigation tabs, and scroll area.

use crisol::egui;
use mdview_ui::{SearchAction, SearchScope, SearchView};

use crisol::components::{Button, ButtonVariant, Component as _, NavTab};

pub(crate) fn show_search(ctx: &egui::Context, view: SearchView<'_>) -> Option<SearchAction> {
    let t = |source: &str| view.translations.t(view.lang, source);
    let title = t("Search");
    let close_label = t("Close");
    let document_label = t("This document");
    let workspace_label = t("Workspace");
    let hint = if view.scope == SearchScope::Workspace {
        t("Search workspace")
    } else {
        t("Search this document")
    };
    let count = view.hits.len();
    let count_label = format!("{} {}", count, if count == 1 { t("result") } else { t("results") });
    let mut action = None;

    crisol::show_popover(ctx, "mdview_search", 560.0, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(title).strong().size(13.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crisol::close_glyph(ui, 14.0, &close_label) {
                    action = Some(SearchAction::Close);
                }
            });
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if Button::new(&document_label)
                .variant(ButtonVariant::Ghost)
                .selected(view.scope == SearchScope::Document)
                .show(ui)
                .clicked()
                && view.scope != SearchScope::Document
            {
                action = Some(SearchAction::Scope(SearchScope::Document));
            }
            if Button::new(&workspace_label)
                .variant(ButtonVariant::Ghost)
                .selected(view.scope == SearchScope::Workspace)
                .show(ui)
                .clicked()
                && view.scope != SearchScope::Workspace
            {
                action = Some(SearchAction::Scope(SearchScope::Workspace));
            }
        });
        ui.add_space(4.0);
        let query = crisol::text_field(ui, view.query, &hint, ui.available_width());
        if view.focus {
            query.request_focus();
        }
        if query.changed() {
            action = Some(SearchAction::Changed);
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if view.running {
                ui.spinner();
            }
            ui.label(egui::RichText::new(count_label).small().weak());
        });
        if let Some(error) = view.error {
            ui.label(egui::RichText::new(error).small().color(ui.visuals().error_fg_color));
        }
        ui.separator();
        if !view.hits.is_empty() {
            let height = (ctx.content_rect().height() - 240.0).clamp(180.0, 720.0);
            egui::ScrollArea::vertical()
                .max_height(height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (index, hit) in view.hits.iter().enumerate() {
                        if let Some(group) = &hit.group {
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new(group)
                                    .size(10.5)
                                    .strong()
                                    .color(ui.visuals().weak_text_color()),
                            );
                        }
                        if NavTab::new(&hit.title).active(index == view.selected).show(ui) {
                            action = Some(SearchAction::Activate(index));
                        }
                        if !hit.detail.is_empty() {
                            ui.label(
                                egui::RichText::new(&hit.detail)
                                    .small()
                                    .color(ui.visuals().weak_text_color()),
                            );
                        }
                        ui.add_space(1.0);
                    }
                });
        }
    });
    action
}
