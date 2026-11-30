//! Compact icon rows for Crisol menus.

use crisol::Icons;
use crisol::egui::{Align2, Role, Sense, WidgetInfo};

/// Menu glyph size, matching the workbench default.
pub(crate) const MENU_ICON_SIZE: f32 = 14.0;

/// A 22 pt context-menu row with a compact glyph, label, and optional shortcut.
pub(crate) fn menu_item(
    ui: &mut crisol::egui::Ui,
    icons: &mut Icons,
    icon: &str,
    label: &str,
    shortcut: Option<&str>,
    danger: bool,
) -> bool {
    let style = crisol::style::get(ui.ctx());
    let width = ui.available_width().max(140.0);
    let enabled = ui.is_enabled();
    let (rect, response) = ui.allocate_exact_size(
        crisol::egui::vec2(width, style.menu_row_height()),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, label));
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, style.inner(), ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let color = if !enabled {
        ui.visuals().weak_text_color().gamma_multiply(0.45)
    } else if danger {
        ui.visuals().error_fg_color
    } else {
        ui.visuals().text_color()
    };
    icons.paint(
        ui,
        icon,
        crisol::egui::pos2(rect.left() + 13.0, rect.center().y),
        MENU_ICON_SIZE,
        color,
    );
    ui.painter().text(
        crisol::egui::pos2(rect.left() + 25.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        style.font(12.0),
        color,
    );
    if let Some(shortcut) = shortcut {
        ui.painter().text(
            crisol::egui::pos2(rect.right() - 6.0, rect.center().y),
            Align2::RIGHT_CENTER,
            shortcut,
            style.font(10.5),
            ui.visuals().weak_text_color(),
        );
    }
    if enabled {
        response
            .on_hover_cursor(crisol::egui::CursorIcon::PointingHand)
            .clicked()
    } else {
        false
    }
}
