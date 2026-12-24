//! The Read / Edit / Split switch of the tab strip.

use crisol::egui::{self, Align2, Sense, WidgetInfo};
use mdview_ui::ViewMode;

/// Height of the control, matching the strip's tool buttons.
const HEIGHT: f32 = 26.0;
const ICON: f32 = 14.0;
/// Width of a segment without its label.
const COMPACT: f32 = 36.0;
/// Space around the icon and the label.
const PADDING: f32 = 9.0;
const GAP: f32 = 6.0;

/// One segment.
pub(crate) struct ModeSegment<'a> {
    pub(crate) mode: ViewMode,
    pub(crate) icon: &'a str,
    pub(crate) label: &'a str,
    pub(crate) enabled: bool,
}

/// The width of each segment, with labels or with icons only.
pub(crate) fn segment_widths(ctx: &egui::Context, segments: &[ModeSegment<'_>], labels: bool) -> Vec<f32> {
    let font = crisol::style::get(ctx).font(12.5);
    segments
        .iter()
        .map(|segment| {
            if !labels {
                return COMPACT;
            }
            let text = ctx.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(segment.label.to_owned(), font.clone(), egui::Color32::PLACEHOLDER)
                    .size()
                    .x
            });
            (PADDING * 2.0 + ICON + GAP + text).ceil()
        })
        .collect()
}

/// Draw the switch and return the mode the user chose.
pub(crate) fn show_mode_switch(
    ui: &mut egui::Ui,
    icons: &mut crisol::Icons,
    segments: &[ModeSegment<'_>],
    selected: Option<ViewMode>,
    labels: bool,
) -> Option<ViewMode> {
    let widths = segment_widths(ui.ctx(), segments, labels);
    let style = crisol::style::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(egui::vec2(widths.iter().sum(), HEIGHT), Sense::hover());
    let visuals = ui.visuals().clone();
    ui.painter().rect(
        rect,
        style.item(),
        visuals.extreme_bg_color,
        style.border(visuals.window_stroke.color),
        egui::StrokeKind::Inside,
    );
    let mut chosen = None;
    let mut left = rect.left();
    for (segment, width) in segments.iter().zip(widths) {
        let cell = egui::Rect::from_min_size(egui::pos2(left, rect.top()), egui::vec2(width, HEIGHT));
        left += width;
        let active = selected == Some(segment.mode);
        let sense = if segment.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(cell, ui.scope_id().with(("mdview_mode", segment.icon)), sense);
        response.widget_info(|| WidgetInfo::selected(egui::Role::RadioButton, segment.enabled, active, segment.label));
        let inner = cell.shrink(2.0);
        if active {
            ui.painter()
                .rect_filled(inner, style.inner(), visuals.selection.bg_fill);
        } else if response.hovered() && segment.enabled {
            ui.painter()
                .rect_filled(inner, style.inner(), visuals.widgets.hovered.weak_bg_fill);
        }
        let color = if !segment.enabled {
            visuals.weak_text_color().gamma_multiply(0.45)
        } else if active {
            visuals.selection.stroke.color
        } else {
            visuals.text_color()
        };
        if labels {
            let icon = egui::pos2(cell.left() + PADDING + ICON / 2.0, cell.center().y);
            icons.paint(ui, segment.icon, icon, ICON, color);
            let text = egui::pos2(cell.left() + PADDING + ICON + GAP, cell.center().y);
            ui.painter()
                .text(text, Align2::LEFT_CENTER, segment.label, style.font(12.5), color);
        } else {
            icons.paint(ui, segment.icon, cell.center(), ICON, color);
        }
        let clicked = segment.enabled && !active && response.clicked();
        if segment.enabled {
            response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(segment.label);
        }
        if clicked {
            chosen = Some(segment.mode);
        }
    }
    chosen
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use egui_kittest::{Harness, kittest::Queryable};

    use super::*;

    #[test]
    fn labels_choose_a_mode_and_disabled_segments_do_not() {
        let chosen = Rc::new(Cell::new(None));
        let sink = chosen.clone();
        let mut icons = crisol::Icons::new();
        let mut harness = Harness::builder()
            .with_size(egui::vec2(400.0, 60.0))
            .with_context_setup(|ctx| mdview_theme::apply_id(ctx, mdview_theme::ThemeId::GithubLight))
            .build_ui(move |ui| {
                let segment = |mode, icon, label, enabled| ModeSegment {
                    mode,
                    icon,
                    label,
                    enabled,
                };
                let segments = [
                    segment(ViewMode::View, "eye", "Read", true),
                    segment(ViewMode::Edit, "edit", "Edit", true),
                    segment(ViewMode::Split, "split", "Split", false),
                ];
                if let Some(mode) = show_mode_switch(ui, &mut icons, &segments, Some(ViewMode::View), true) {
                    sink.set(Some(mode));
                }
            });
        harness.run();
        harness.snapshot("mode-switch");
        harness.get_by_label("Split").click();
        harness.run();
        assert_eq!(chosen.get(), None);
        harness.get_by_label("Edit").click();
        harness.run();
        assert_eq!(chosen.get(), Some(ViewMode::Edit));
    }
}
