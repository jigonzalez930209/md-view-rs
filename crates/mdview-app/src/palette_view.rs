//! The command palette and quick-open window.
//!
//! It keeps Crisol's palette state and ranking, and adds what its window lacks: arrow keys
//! move the highlighted row, and a long path is shortened instead of covering the name.

use crisol::egui::{self, Align2, Context, Id, Key, Modal, Modifiers, RichText, ScrollArea, Sense};
use crisol::{PaletteItem, PaletteLabels, PaletteState};
use mdview_ui::Command;

/// Show the palette and return the command of the row that ran.
pub(crate) fn show_palette(
    ctx: &Context,
    state: &mut PaletteState,
    labels: PaletteLabels<'_>,
    items: &[PaletteItem<Command>],
) -> Option<Command> {
    if !state.open {
        return None;
    }
    let cursor = Id::unique("mdview_palette_cursor");
    let (query, mut selected) = ctx
        .data(|data| data.get_temp::<(String, usize)>(cursor))
        .unwrap_or_default();
    if query != state.query {
        selected = 0;
    }
    // Taken before the text field sees them.
    let (up, down) = ctx.input_mut(|input| {
        (
            input.count_and_consume_key(Modifiers::NONE, Key::ArrowUp),
            input.count_and_consume_key(Modifiers::NONE, Key::ArrowDown),
        )
    });
    let mut chosen = None;
    let mut keep_open = true;
    let style = crisol::style::get(ctx);
    let visuals = ctx.style_of(ctx.theme()).visuals.clone();
    let frame = egui::Frame::new()
        .fill(visuals.window_fill)
        .stroke(style.border(visuals.window_stroke.color))
        .corner_radius(style.dialog())
        .inner_margin(egui::Margin::same(14))
        .shadow(visuals.window_shadow);
    let dialog = Modal::new(Id::unique("mdview_palette")).frame(frame).show(ctx, |ui| {
        ui.set_width(560.0_f32.min(ctx.content_rect().width() - 60.0));
        ui.horizontal(|ui| {
            ui.label(RichText::new(labels.title).size(style.font_size(15.0)).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crisol::close_glyph(ui, 14.0, labels.close) {
                    keep_open = false;
                }
            });
        });
        ui.add_space(8.0);
        crisol::text_field(ui, &mut state.query, labels.hint, ui.available_width()).request_focus();
        ui.add_space(8.0);
        let matches = crisol::fuzzy_filter(items, &state.query, &state.recent);
        if state.query != query {
            selected = 0;
        }
        selected = (selected + down)
            .saturating_sub(up)
            .min(matches.len().saturating_sub(1));
        // A fixed height keeps the field in place while the matches change.
        let height = 320.0_f32.min(ctx.content_rect().height() - 160.0);
        ScrollArea::vertical()
            .max_height(height)
            .min_scrolled_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if matches.is_empty() {
                    ui.label(RichText::new(labels.empty).weak());
                }
                for (index, item) in matches.iter().enumerate() {
                    let response = palette_row(ui, item, index == selected);
                    if index == selected && up + down > 0 {
                        response.scroll_to_me(None);
                    }
                    if response.clicked() {
                        chosen = Some((*item).clone());
                    }
                }
            });
        if ctx.input(|input| input.key_pressed(Key::Enter))
            && let Some(item) = matches.get(selected)
        {
            chosen = Some((*item).clone());
        }
    });
    if dialog.backdrop_response.clicked() || ctx.input(|input| input.key_pressed(Key::Escape)) {
        keep_open = false;
    }
    if let Some(item) = &chosen {
        state.record(item.label.clone());
        keep_open = false;
    }
    state.open = keep_open;
    ctx.data_mut(|data| {
        if keep_open {
            data.insert_temp(cursor, (state.query.clone(), selected));
        } else {
            data.remove::<(String, usize)>(cursor);
        }
    });
    chosen.map(|item| item.value)
}

fn palette_row(ui: &mut egui::Ui, item: &PaletteItem<Command>, selected: bool) -> egui::Response {
    let style = crisol::style::get(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), style.list_row_height()),
        Sense::click(),
    );
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, selected, &item.label));
    let visuals = ui.visuals();
    if selected {
        ui.painter().rect_filled(rect, style.item(), visuals.selection.bg_fill);
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, style.item(), visuals.widgets.hovered.weak_bg_fill);
    }
    let used = mdview_ui::paint_elided(
        ui,
        egui::pos2(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        &item.label,
        style.font(12.5),
        visuals.text_color(),
        rect.width() - 20.0,
    );
    let room = rect.width() - 20.0 - used - 16.0;
    if !item.detail.is_empty() && room > 40.0 {
        let detail = crisol::ellipsize_start(&item.detail, (room / 6.2) as usize);
        mdview_ui::paint_elided(
            ui,
            egui::pos2(rect.right() - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            &detail,
            style.font(11.5),
            visuals.weak_text_color(),
            room,
        );
    }
    response
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use egui_kittest::Harness;

    use super::*;

    #[test]
    fn arrow_keys_choose_the_row_that_enter_runs() {
        let picked = Rc::new(RefCell::new(None));
        let sink = picked.clone();
        let mut state = PaletteState::default();
        state.open();
        let items: Vec<PaletteItem<Command>> =
            [("New", Command::New), ("Open", Command::Open), ("Save", Command::Save)]
                .into_iter()
                .map(|(label, value)| PaletteItem {
                    label: label.to_owned(),
                    detail: String::new(),
                    value,
                })
                .collect();
        let mut harness = Harness::builder()
            .with_size(egui::vec2(700.0, 500.0))
            .build_ui(move |ui| {
                let labels = PaletteLabels {
                    title: "Command Palette",
                    hint: "Type a command",
                    empty: "No matches",
                    close: "Close",
                };
                if let Some(command) = show_palette(ui.ctx(), &mut state, labels, &items) {
                    *sink.borrow_mut() = Some(command);
                }
            });
        harness.run();
        for key in [Key::ArrowDown, Key::ArrowDown, Key::ArrowDown, Key::ArrowUp, Key::Enter] {
            harness.key_press(key);
            harness.run();
        }
        assert_eq!(*picked.borrow(), Some(Command::Open));
    }
}
