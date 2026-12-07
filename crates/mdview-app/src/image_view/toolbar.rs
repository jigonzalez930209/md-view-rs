//! The floating zoom toolbar of the image viewer tab.

use crisol::egui;

use super::ImageView;

/// Paint the zoom toolbar at the top right of `viewport`.
pub(crate) fn toolbar(ui: &mut egui::Ui, viewport: egui::Rect, view: &mut ImageView, label: &str) {
    let position = egui::pos2(
        (viewport.right() - 330.0).max(viewport.left() + 8.0),
        viewport.top() + 8.0,
    );
    egui::Area::new(ui.scope_id().with("image-view-toolbar"))
        .order(egui::Order::Middle)
        .fixed_pos(position)
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(ui.visuals().window_fill)
                .stroke(egui::Stroke::new(1.0, ui.visuals().window_stroke.color))
                .corner_radius(6)
                .inner_margin(egui::Margin::symmetric(6, 3))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui.small_button("−").on_hover_text("Zoom out").clicked() {
                            view.set_zoom(view.target_zoom() / super::BUTTON_STEP);
                        }
                        ui.label(
                            egui::RichText::new(format!("{:.0}%", view.zoom * 100.0))
                                .size(11.0)
                                .monospace(),
                        );
                        if ui.small_button("+").on_hover_text("Zoom in").clicked() {
                            view.set_zoom(view.target_zoom() * super::BUTTON_STEP);
                        }
                        if ui
                            .selectable_label(view.fit, "Fit")
                            .on_hover_text("Fit to window")
                            .clicked()
                        {
                            view.fit = true;
                        }
                        let actual = !view.fit && (view.zoom - 1.0).abs() < 0.001;
                        if ui
                            .selectable_label(actual, "100%")
                            .on_hover_text("Actual size")
                            .clicked()
                        {
                            view.set_zoom(1.0);
                        }
                        ui.label(
                            egui::RichText::new(label)
                                .size(10.5)
                                .color(ui.visuals().weak_text_color()),
                        );
                    });
                });
        });
}
