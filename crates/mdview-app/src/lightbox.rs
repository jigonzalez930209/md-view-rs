//! Image lightbox with zoom and pan.

use crisol::egui;
use mdview_media::MediaRequest;

use crate::app::MdViewApp;
use crate::image_view::ImageView;
use crate::zoom_raster::{Shown, ZoomRaster};

/// The largest lightbox zoom of a vector image; raster images stop at 4x.
const MAX_VECTOR_SCALE: f32 = 16.0;

/// The open lightbox state.
pub struct LightboxState {
    /// The image request.
    pub request: MediaRequest,
    /// Alternative text.
    pub alt: String,
    /// Display scale, relative to the image's logical size.
    pub scale: f32,
    /// Fit the image to the window.
    pub fit: bool,
    /// Pan offset from the center.
    pub pan: egui::Vec2,
    /// The zoom-aware raster for animated images, played by the media runtime.
    raster: ZoomRaster,
    /// The tiled view for still images, created on the first frame.
    view: Option<ImageView>,
}

impl LightboxState {
    /// Build a lightbox from a resolved media request.
    pub fn new(request: MediaRequest, alt: String) -> Self {
        Self {
            request,
            alt,
            scale: 1.0,
            fit: true,
            pan: egui::Vec2::ZERO,
            raster: ZoomRaster::default(),
            view: None,
        }
    }

    fn max_scale(&self) -> f32 {
        if ZoomRaster::is_vector(&self.request) {
            MAX_VECTOR_SCALE
        } else {
            4.0
        }
    }

    /// Zoom by `factor` keeping the image point under `anchor` still.
    fn zoom_at(&mut self, factor: f32, anchor: egui::Pos2, viewport: egui::Rect) {
        let previous = self.scale;
        let next = (previous * factor).clamp(0.1, self.max_scale());
        let image_point = (anchor - viewport.center() - self.pan) / previous;
        self.pan = anchor - viewport.center() - image_point * next;
        self.scale = next;
        self.fit = false;
    }
}

impl MdViewApp {
    /// Show the lightbox window when one is open.
    pub(crate) fn show_lightbox(&mut self, ctx: &egui::Context) {
        let Some(mut state) = self.lightbox.take() else {
            return;
        };
        let mut open = true;
        let title = if state.alt.is_empty() {
            "Image".to_owned()
        } else {
            state.alt.clone()
        };
        let media = &self.media;
        let view = state
            .view
            .get_or_insert_with(|| ImageView::new(ctx, media.with_policy(&state.request)).with_label("lightbox"));
        if !view.is_animated() {
            self.show_still_lightbox(ctx, state, &title);
            return;
        }
        let base = state.request.clone();
        let (shown, _key) = state.raster.resolve(&mut self.media, ctx, &base, state.scale);
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            open = false;
        }
        let max_scale = state.max_scale();
        let vector = ZoomRaster::is_vector(&state.request);
        crisol::components::Dialog::new("mdview_lightbox", &title, &mut open)
            .width(860.0)
            .show(ctx, |ui| {
                ui.set_min_height(560.0);
                ui.horizontal(|ui| {
                    if crisol::secondary_button(ui, "Fit").clicked() {
                        state.fit = true;
                        state.pan = egui::Vec2::ZERO;
                    }
                    for (label, value) in [("50%", 0.5), ("100%", 1.0), ("200%", 2.0)] {
                        if ui
                            .selectable_label((state.scale - value).abs() < 0.01 && !state.fit, label)
                            .clicked()
                        {
                            state.fit = false;
                            state.scale = value;
                            state.pan = egui::Vec2::ZERO;
                        }
                    }
                    if crisol::secondary_button(ui, "−").clicked() {
                        state.fit = false;
                        state.scale = (state.scale / 1.2).max(0.1);
                    }
                    if crisol::secondary_button(ui, "+").clicked() {
                        state.fit = false;
                        state.scale = (state.scale * 1.2).min(max_scale);
                    }
                    ui.label(
                        egui::RichText::new(format!("{:.0}%", state.scale * 100.0))
                            .small()
                            .weak(),
                    );
                });
                ui.separator();
                match shown {
                    Shown::Loading => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Loading image…");
                        });
                    }
                    Shown::Ready(texture, points) => {
                        let available = (ui.available_size() - egui::vec2(8.0, 8.0)).max(egui::vec2(200.0, 160.0));
                        let (viewport, _) = ui.allocate_exact_size(available, egui::Sense::hover());
                        if state.fit {
                            let cap = if vector { max_scale } else { 1.0 };
                            state.scale = (available.x / points.x).min(available.y / points.y).min(cap);
                            state.pan = egui::Vec2::ZERO;
                        }
                        state.scale = state.scale.clamp(0.1, max_scale);
                        let size = points * state.scale;
                        let center = viewport.center() + state.pan;
                        let image_rect = egui::Rect::from_center_size(center, size);
                        let painter = ui.painter().with_clip_rect(viewport);
                        painter.image(
                            texture.id(),
                            image_rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                        let response = ui.interact(
                            viewport,
                            ui.scope_id().with("lightbox-image"),
                            egui::Sense::click_and_drag(),
                        );
                        if response.dragged() {
                            state.pan += response.drag_delta();
                            state.fit = false;
                        }
                        // The wheel and pinch zoom around the pointer. The scroll is consumed
                        // so the viewer or document under the dialog does not move with it.
                        if let Some(pointer) = response.hover_pos() {
                            let (wheel, pinch) = ui.input_mut(|input| {
                                let wheel = input.smooth_scroll_delta.y;
                                input.smooth_scroll_delta = egui::Vec2::ZERO;
                                (wheel, input.zoom_delta())
                            });
                            let mut factor = pinch;
                            if wheel.abs() > 0.0 {
                                factor *= (1.0 + wheel * 0.0015).clamp(0.8, 1.25);
                            }
                            if (factor - 1.0).abs() > 0.0001 {
                                state.zoom_at(factor, pointer, viewport);
                            }
                        }
                    }
                    Shown::Error(error) => {
                        ui.colored_label(ui.visuals().error_fg_color, error);
                    }
                }
            });
        if open {
            self.lightbox = Some(state);
        }
    }

    /// The lightbox for a still image: the tiled view under a zoom bar.
    fn show_still_lightbox(&mut self, ctx: &egui::Context, mut state: LightboxState, title: &str) {
        let mut open = !ctx.input(|input| input.key_pressed(egui::Key::Escape));
        crisol::components::Dialog::new("mdview_lightbox", title, &mut open)
            .width(860.0)
            .show(ctx, |ui| {
                ui.set_min_height(560.0);
                let Some(view) = state.view.as_mut() else {
                    return;
                };
                ui.horizontal(|ui| {
                    if crisol::secondary_button(ui, "Fit").clicked() {
                        view.fit = true;
                    }
                    for (label, value) in [("50%", 0.5), ("100%", 1.0), ("200%", 2.0)] {
                        let active = !view.fit && (view.zoom - value).abs() < 0.001;
                        if ui.selectable_label(active, label).clicked() {
                            view.set_zoom(value);
                        }
                    }
                    if crisol::secondary_button(ui, "−").clicked() {
                        view.set_zoom(view.target_zoom() / crate::image_view::BUTTON_STEP);
                    }
                    if crisol::secondary_button(ui, "+").clicked() {
                        view.set_zoom(view.target_zoom() * crate::image_view::BUTTON_STEP);
                    }
                    ui.label(egui::RichText::new(format!("{:.0}%", view.zoom * 100.0)).small().weak());
                });
                ui.separator();
                let available = (ui.available_size() - egui::vec2(8.0, 8.0)).max(egui::vec2(200.0, 160.0));
                let (viewport, _) = ui.allocate_exact_size(available, egui::Sense::hover());
                view.show(ui, viewport, true);
            });
        if open {
            self.lightbox = Some(state);
        }
    }
}
