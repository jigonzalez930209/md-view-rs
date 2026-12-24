//! Compact icon rows for Crisol menus.

use crisol::Icons;
use crisol::egui::{self, Align2, Rect, Response, Role, Sense, WidgetInfo};

/// Menu glyph size, matching the workbench default.
pub(crate) const MENU_ICON_SIZE: f32 = 14.0;
/// Where the label starts, after the glyph column.
const LABEL_X: f32 = 25.0;

/// A 22 pt context-menu row with a compact glyph, label, and optional shortcut.
pub(crate) fn menu_item(
    ui: &mut egui::Ui,
    icons: &mut Icons,
    icon: &str,
    label: &str,
    shortcut: Option<&str>,
    danger: bool,
) -> bool {
    menu_item_enabled(ui, icons, icon, label, shortcut, danger, true)
}

/// [`menu_item`] that can be shown dimmed, so a menu keeps its shape when a command does
/// not apply.
pub(crate) fn menu_item_enabled(
    ui: &mut egui::Ui,
    icons: &mut Icons,
    icon: &str,
    label: &str,
    shortcut: Option<&str>,
    danger: bool,
    enabled: bool,
) -> bool {
    let (rect, response) = menu_row(ui, label, shortcut, danger, enabled);
    response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, label));
    icons.paint(
        ui,
        icon,
        egui::pos2(rect.left() + 13.0, rect.center().y),
        MENU_ICON_SIZE,
        row_color(ui, danger, enabled),
    );
    enabled && response.clicked()
}

/// A menu row for a setting that is on or off, with a check mark in the glyph column.
pub(crate) fn menu_check(ui: &mut egui::Ui, label: &str, shortcut: Option<&str>, on: bool, enabled: bool) -> bool {
    let (rect, response) = menu_row(ui, label, shortcut, false, enabled);
    response.widget_info(|| WidgetInfo::selected(Role::MenuItemCheckBox, enabled, on, label));
    if on {
        let center = egui::pos2(rect.left() + 13.0, rect.center().y);
        let stroke = egui::Stroke::new(1.6, row_color(ui, false, enabled));
        let points = [(-4.5, 0.0), (-1.5, 3.0), (4.5, -3.5)].map(|(x, y)| center + egui::vec2(x, y));
        ui.painter().line_segment([points[0], points[1]], stroke);
        ui.painter().line_segment([points[1], points[2]], stroke);
    }
    enabled && response.clicked()
}

fn row_color(ui: &egui::Ui, danger: bool, enabled: bool) -> egui::Color32 {
    if !enabled {
        ui.visuals().weak_text_color().gamma_multiply(0.55)
    } else if danger {
        ui.visuals().error_fg_color
    } else {
        ui.visuals().text_color()
    }
}

/// Allocate and paint a row: everything except its glyph.
fn menu_row(ui: &mut egui::Ui, label: &str, shortcut: Option<&str>, danger: bool, enabled: bool) -> (Rect, Response) {
    let style = crisol::style::get(ui.ctx());
    let shortcut = shortcut.map(platform_shortcut);
    // The row is as wide as its content: a popup's available width is far wider than any
    // menu, and a fixed width cuts translated labels. Rows of one menu share the widest
    // row's width, remembered from the last frame.
    let text_width = |text: &str, size: f32| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), style.font(size), egui::Color32::PLACEHOLDER)
            .size()
            .x
    };
    let content = LABEL_X
        + text_width(label, 12.0)
        + shortcut
            .as_deref()
            .map_or(0.0, |shortcut| 24.0 + text_width(shortcut, 10.5))
        + 10.0;
    let shared = ui.scope_id().with("mdview_menu_row_width");
    let widest = ui.data(|data| data.get_temp::<f32>(shared)).unwrap_or(0.0);
    let width = content.max(widest).max(ui.min_rect().width()).max(140.0);
    if width > widest {
        ui.data_mut(|data| data.insert_temp(shared, width));
        ui.ctx().request_repaint();
    }
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, style.menu_row_height()),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    if enabled && (response.hovered() || response.has_focus()) {
        ui.painter()
            .rect_filled(rect, style.inner(), ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let color = row_color(ui, danger, enabled);
    ui.painter().text(
        egui::pos2(rect.left() + LABEL_X, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        style.font(12.0),
        color,
    );
    if let Some(shortcut) = shortcut {
        let weak = ui.visuals().weak_text_color();
        ui.painter().text(
            egui::pos2(rect.right() - 6.0, rect.center().y),
            Align2::RIGHT_CENTER,
            shortcut,
            style.font(10.5),
            if enabled { weak } else { color },
        );
    }
    let response = if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    (rect, response)
}

/// A menu shortcut as the platform writes it. Ctrl+Tab is Control on macOS too.
pub(crate) fn platform_shortcut(shortcut: &str) -> String {
    shortcut_text(shortcut, cfg!(target_os = "macos"))
}

/// macOS keys are spelled out: no bundled font has both ⌘ and ⌥, so the symbols would be
/// painted as empty boxes.
fn shortcut_text(shortcut: &str, macos: bool) -> String {
    if macos && !shortcut.ends_with("Tab") {
        shortcut.replace("Ctrl+", "Cmd+").replace("Alt+", "Option+")
    } else {
        shortcut.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use egui_kittest::Harness;

    use super::*;

    #[test]
    fn menu_rows_fit_their_content_instead_of_the_popup() {
        let widths = Rc::new(Cell::new((0.0, 0.0)));
        let sink = widths.clone();
        let mut icons = Icons::new();
        let mut harness = Harness::builder()
            .with_size(egui::vec2(900.0, 200.0))
            .build_ui(move |ui| {
                menu_item(ui, &mut icons, "file", "Short", None, false);
                let short = ui.min_rect().width();
                menu_item(
                    ui,
                    &mut icons,
                    "file",
                    "Archivo nuevo en el espacio de trabajo",
                    Some("Ctrl+Shift+O"),
                    false,
                );
                sink.set((short, ui.min_rect().width()));
            });
        harness.run();
        let (short, long) = widths.get();
        assert!(long > 200.0 && long < 400.0, "{long}");
        assert!((short - long).abs() < 0.5, "rows differ: {short} {long}");
    }

    #[test]
    fn mac_shortcuts_only_use_characters_the_ui_font_has() {
        assert_eq!(shortcut_text("Ctrl+Shift+O", true), "Cmd+Shift+O");
        assert_eq!(shortcut_text("Alt+Left", true), "Option+Left");
        assert_eq!(shortcut_text("Ctrl+Shift+Tab", true), "Ctrl+Shift+Tab");
        assert_eq!(shortcut_text("Ctrl+Shift+O", false), "Ctrl+Shift+O");
    }
}
