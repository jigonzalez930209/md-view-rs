//! Crisol title bar with 5 pt outer content margins.
//!
//! This mirrors `crisol::show_title_bar`, but the application requires the logo and
//! window controls to sit exactly 5 pt from the window edges. The painted background
//! still covers the full panel.

use crisol::egui::{Align, Align2, Color32, Image, Layout, Rect, Role, Sense, Ui, UiBuilder, Vec2, WidgetInfo};
use crisol::metrics::{ICON_LARGE, ICON_SMALL};
use crisol::{Icons, Pill, TitleBar, TitleBarOutput, WindowAction};

/// Content margin on both sides, in points.
const EDGE_MARGIN: f32 = 5.0;
/// Window control cells fill the title-bar height; the close button ends at the margin.
const WINDOW_BUTTON_WIDTH: f32 = 46.0;
const WINDOW_BUTTON_HEIGHT: f32 = 34.0;

pub(crate) fn show_title_bar(
    ui: &mut Ui,
    icons: &mut Icons,
    bar: &TitleBar<'_>,
    left: impl FnOnce(&mut Ui, &mut Icons),
    right: impl FnOnce(&mut Ui, &mut Icons),
) -> TitleBarOutput {
    // The title-bar panel has an 8 pt inner margin. Use its full clip rectangle so the
    // requested 5 pt margins are measured from the actual window edges and the content
    // spans the full title-bar height.
    let rect = ui.clip_rect();
    let mut output = TitleBarOutput::default();
    ui.painter().rect_filled(rect, 0.0, ui.visuals().panel_fill);

    let left_edge = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                flat_menu_style(ui);
                ui.add_space(EDGE_MARGIN);
                if let Some(texture) = icons.texture(ui.ctx(), bar.logo) {
                    ui.add(Image::new(&texture).fit_to_exact_size(Vec2::splat(ICON_LARGE)));
                }
                ui.add_space(8.0);
                left(ui, icons);
            },
        )
        .response
        .rect
        .right();

    let right_edge = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::right_to_left(Align::Center)),
            |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                ui.add_space(EDGE_MARGIN);
                let labels = bar.labels;
                if window_button(ui, icons, "close", true, labels.close) {
                    output.window = Some(WindowAction::Close);
                }
                let (icon, tooltip) = if bar.maximized {
                    ("restore", labels.restore)
                } else {
                    ("maximize", labels.maximize)
                };
                if window_button(ui, icons, icon, false, tooltip) {
                    output.window = Some(WindowAction::ToggleMaximize);
                }
                if window_button(ui, icons, "minimize", false, labels.minimize) {
                    output.window = Some(WindowAction::Minimize);
                }
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);
                ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                right(ui, icons);
                ui.add_space(2.0);
            },
        )
        .response
        .rect
        .left();

    // Every empty point between the menus and the window controls moves the window, as in a
    // system title bar. A narrow strip around the center was too hard to find on a large
    // restored window. The pill registers after this and keeps its clicks.
    let drag = drag_rect(rect, left_edge, right_edge);
    let response = ui.interact(drag, ui.scope_id().with("title_bar_drag"), Sense::click_and_drag());
    if response.drag_started() {
        ui.ctx().send_viewport_cmd(crisol::egui::ViewportCommand::StartDrag);
    }
    if response.double_clicked() {
        output.window = Some(WindowAction::ToggleMaximize);
    }

    if let Some(pill) = bar.pill {
        let center = crisol::egui::pos2((right_edge - 58.0).max(left_edge + 12.0), rect.center().y);
        output.pill_clicked = pill_button(ui, icons, center, &pill);
    }
    if !bar.title.is_empty() {
        let marker = if bar.dirty { " •" } else { "" };
        let title = format!("{}{marker}", bar.title);
        let font = crisol::style::get(ui.ctx()).font(12.5);
        let color = ui.visuals().text_color();
        // Centered in the window while it fits between the menus and the controls, then
        // moved and finally shortened. The pill sits at the right end of the gap.
        let right = if bar.pill.is_some() {
            drag.right() - 114.0
        } else {
            drag.right()
        };
        let room = right - drag.left();
        if room > 32.0 {
            let width = ui
                .painter()
                .layout_no_wrap(title.clone(), font.clone(), color)
                .size()
                .x
                .min(room);
            let center = rect.center().x.clamp(drag.left() + width / 2.0, right - width / 2.0);
            let position = crisol::egui::pos2(center, rect.center().y);
            mdview_ui::paint_elided(ui, position, Align2::CENTER_CENTER, &title, font, color, room);
        }
    }
    output
}

/// The title-bar area that moves the window: from the end of the menus to the start of the
/// window controls, the full bar height, with a small gap so neither neighbour loses clicks.
fn drag_rect(bar: Rect, left_edge: f32, right_edge: f32) -> Rect {
    const GAP: f32 = 4.0;
    let left = (left_edge + GAP).clamp(bar.left(), bar.right());
    let right = (right_edge - GAP).clamp(left, bar.right());
    Rect::from_min_max(
        crisol::egui::pos2(left, bar.top()),
        crisol::egui::pos2(right, bar.bottom()),
    )
}

fn flat_menu_style(ui: &mut Ui) {
    ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
    ui.spacing_mut().button_padding = Vec2::new(9.0, 4.0);
    let font = crisol::style::get(ui.ctx()).font(13.0);
    ui.style_mut().text_styles.insert(crisol::egui::TextStyle::Button, font);
    let visuals = ui.visuals_mut();
    visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_stroke = crisol::egui::Stroke::NONE;
    visuals.widgets.hovered.bg_stroke = crisol::egui::Stroke::NONE;
    visuals.widgets.active.bg_stroke = crisol::egui::Stroke::NONE;
}

fn window_button(ui: &mut Ui, icons: &mut Icons, icon: &str, close: bool, tooltip: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(WINDOW_BUTTON_WIDTH, WINDOW_BUTTON_HEIGHT), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, tooltip));
    let hovered = response.hovered();
    let fill = match (hovered, close) {
        (true, true) => Color32::from_rgb(196, 43, 28),
        (true, false) => ui.visuals().widgets.hovered.weak_bg_fill,
        (false, _) => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(rect, 0.0, fill);
    let color = if hovered && close {
        Color32::WHITE
    } else {
        ui.visuals().text_color()
    };
    // `put` advances the layout cursor to the glyph edge, which made adjacent window
    // controls overlap. Paint at the allocated cell instead.
    icons.paint(ui, icon, rect.center(), ICON_SMALL, color);
    response.on_hover_text(tooltip).clicked()
}

fn pill_button(ui: &mut Ui, icons: &mut Icons, center: crisol::egui::Pos2, pill: &Pill<'_>) -> bool {
    let rect = Rect::from_center_size(center, Vec2::new(104.0, 24.0));
    let response = ui.interact(rect, ui.scope_id().with("title_bar_pill"), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, pill.label));
    let fill = if response.hovered() {
        ui.visuals().widgets.hovered.weak_bg_fill
    } else {
        ui.visuals().widgets.inactive.weak_bg_fill
    };
    ui.painter()
        .rect_filled(rect, crisol::style::get(ui.ctx()).pill(rect.height()), fill);
    ui.painter().rect_stroke(
        rect,
        crisol::style::get(ui.ctx()).pill(rect.height()),
        ui.visuals().widgets.noninteractive.bg_stroke,
        crisol::egui::StrokeKind::Inside,
    );
    let color = ui.visuals().text_color();
    icons.paint(
        ui,
        pill.icon,
        crisol::egui::pos2(rect.left() + 17.0, rect.center().y),
        ICON_SMALL,
        color,
    );
    ui.painter().text(
        crisol::egui::pos2(rect.left() + 29.0, rect.center().y),
        Align2::LEFT_CENTER,
        pill.label,
        crisol::style::get(ui.ctx()).font(12.0),
        color,
    );
    let response = if pill.tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(pill.tooltip)
    };
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_gap_between_menus_and_controls_drags_the_window() {
        let bar = Rect::from_min_max(crisol::egui::pos2(0.0, 0.0), crisol::egui::pos2(1600.0, 38.0));
        let drag = drag_rect(bar, 420.0, 1300.0);
        assert_eq!((drag.left(), drag.right()), (424.0, 1296.0));
        assert_eq!((drag.top(), drag.bottom()), (0.0, 38.0));
        // A quarter of a wide window was outside the old 140 pt strip.
        assert!(drag.x_range().contains(bar.width() * 0.3));
    }

    #[test]
    fn a_crowded_bar_leaves_an_empty_drag_area_instead_of_an_inverted_one() {
        let bar = Rect::from_min_max(crisol::egui::pos2(0.0, 0.0), crisol::egui::pos2(640.0, 38.0));
        let drag = drag_rect(bar, 500.0, 480.0);
        assert!(drag.width() >= 0.0);
        assert!(drag.left() >= bar.left() && drag.right() <= bar.right());
    }

    /// Dragging from an empty point of a real bar asks the window manager to move the window.
    fn drag_from(x: f32) -> bool {
        use crisol::egui::{self, Event, PointerButton, Pos2, RawInput};
        let ctx = egui::Context::default();
        let mut icons = Icons::new();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 38.0));
        let mut started = false;
        let mut frame = |events: Vec<Event>| {
            let input = RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let bar = TitleBar::new("document.md");
                show_title_bar(ui, &mut icons, &bar, |_, _| {}, |_, _| {});
            });
            output.textures_delta.clear();
            started |= output.viewport_output.values().any(|viewport| {
                viewport
                    .commands
                    .iter()
                    .any(|command| matches!(command, egui::ViewportCommand::StartDrag))
            });
        };
        let at = Pos2::new(x, 17.0);
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(vec![]);
        frame(vec![Event::PointerMoved(at)]);
        frame(vec![button(true)]);
        frame(vec![Event::PointerMoved(at + Vec2::new(30.0, 0.0))]);
        frame(vec![Event::PointerMoved(at + Vec2::new(60.0, 0.0))]);
        started
    }

    #[test]
    fn dragging_empty_title_bar_space_starts_a_window_drag() {
        // Far from the title text (centered at 500) and from the menus and controls.
        assert!(drag_from(250.0), "left of the title");
        assert!(drag_from(380.0), "just left of the title");
        assert!(drag_from(700.0), "right of the title");
    }
}
