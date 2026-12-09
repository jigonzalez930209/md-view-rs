//! A zoomable image view shared by the image viewer tab and the lightbox, modelled on
//! GNOME Loupe.
//!
//! - Zoom: wheel notches step by 1.3x and animate over 200 ms around the pointer;
//!   touchpads and pinches zoom continuously. While the zoom moves, the GPU scales what
//!   is already on screen; tiles are rendered only for the zoom the gesture ends at.
//! - SVG: parsed once and painted as a base layer plus viewport-sized tiles at the exact
//!   screen scale (see `vector`), so a resting view is pixel-for-pixel what the
//!   rasterizer produces at that size.
//! - Raster images: decoded once at full resolution with a pyramid of halved levels;
//!   reduced views sample the level just above the screen size (no aliasing) and views
//!   past 3 device pixels per image pixel sample the nearest pixel (crisp pixels).
//! - Animated images are left to the media runtime (`ImageView::is_animated`).

mod toolbar;
mod vector;
mod worker;

pub(crate) use toolbar::toolbar;

use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use crisol::egui;
use mdview_media::{MediaRequest, Raster};

use vector::VectorContent;
use worker::{Done, TilePool};

/// Device pixels per image pixel past which raster images sample the nearest pixel.
const NEAREST_FROM: f32 = 3.0;
/// Zoom step of one wheel notch (Loupe: 1.3).
const WHEEL_STEP: f32 = 1.3;
/// Zoom step of a toolbar button (Loupe: 1.5).
pub(crate) const BUTTON_STEP: f32 = 1.5;
/// Zoom per point of touchpad scrolling (Loupe: 1.005).
const SURFACE_STEP: f32 = 1.005;
/// Duration of an animated zoom step (Loupe: 200 ms).
const ANIMATION: Duration = Duration::from_millis(200);
/// Quiet time after touchpad or pinch zooming before tiles are rendered.
const SURFACE_SETTLE: Duration = Duration::from_millis(50);

enum Content {
    Loading,
    Failed(String),
    Animated,
    Vector(VectorContent),
    Raster(RasterContent),
}

struct RasterContent {
    levels: Vec<Raster>,
    textures: Vec<Option<egui::TextureHandle>>,
    nearest: Option<egui::TextureHandle>,
}

/// An animated zoom from `from` to `to`, anchored at a point of the viewport.
#[derive(Clone, Copy)]
struct Animation {
    from: f32,
    to: f32,
    started: Instant,
    /// The anchor, relative to the viewport center.
    anchor: egui::Vec2,
}

/// What the view reports after a frame.
#[derive(Default)]
pub(crate) struct ViewResponse {
    /// The image was clicked (not dragged).
    pub clicked: bool,
}

/// A zoomable, pannable image.
pub(crate) struct ImageView {
    content: Content,
    receiver: Receiver<Done>,
    sender: Sender<Done>,
    /// Display scale: points per natural unit (an SVG user unit, or an image pixel at 1
    /// device pixel per pixel).
    pub zoom: f32,
    /// Fit the image to the viewport.
    pub fit: bool,
    /// Pan offset of the image center from the viewport center, in points.
    pub pan: egui::Vec2,
    animation: Option<Animation>,
    /// When the zoom last changed without an animation (touchpad, pinch).
    direct_change: Option<Instant>,
    frame: u64,
    max_zoom: f32,
    /// The diagnostics prefix: `image` in the viewer tab, `lightbox` in the overlay.
    label: &'static str,
}

impl ImageView {
    /// Start loading `request` in the background.
    pub(crate) fn new(ctx: &egui::Context, request: MediaRequest) -> Self {
        let max_side = ctx.input(|input| input.max_texture_side).clamp(256, 16_384) as u32;
        let (receiver, sender) = worker::open(request, max_side, ctx.clone());
        Self {
            content: Content::Loading,
            receiver,
            sender,
            zoom: 1.0,
            fit: true,
            pan: egui::Vec2::ZERO,
            animation: None,
            direct_change: None,
            frame: 0,
            max_zoom: 32.0,
            label: "image",
        }
    }

    /// Name this view in its diagnostics (`lightbox` for the overlay copy).
    pub(crate) fn with_label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    /// Whether the source is animated (painted by the media runtime instead).
    pub(crate) fn is_animated(&self) -> bool {
        matches!(self.content, Content::Animated)
    }

    /// Whether the source is a vector image.
    pub(crate) fn is_vector(&self) -> bool {
        matches!(self.content, Content::Vector(_))
    }

    /// The zoom the view is heading to (the current zoom when nothing animates).
    pub(crate) fn target_zoom(&self) -> f32 {
        self.animation.map_or(self.zoom, |animation| animation.to)
    }

    /// Whether the view shows its final pixels: the source loaded, the zoom at rest and,
    /// for an SVG, every visible tile at the exact scale painted.
    #[cfg(test)]
    pub(crate) fn is_settled(&self) -> bool {
        let resting = self.animation.is_none() && self.direct_change.is_none();
        match &self.content {
            Content::Loading => false,
            Content::Vector(vector) => resting && vector.missing == 0,
            _ => resting,
        }
    }

    /// Zoom to `zoom` around the viewport center with an animation (toolbar buttons).
    pub(crate) fn set_zoom(&mut self, zoom: f32) {
        self.animate_to(zoom, egui::Vec2::ZERO);
    }

    fn animate_to(&mut self, zoom: f32, anchor: egui::Vec2) {
        let to = zoom.clamp(0.02, self.max_zoom);
        self.fit = false;
        self.direct_change = None;
        self.animation = Some(Animation {
            from: self.zoom,
            to,
            started: Instant::now(),
            anchor,
        });
        log::debug!("{} zoom scale={:.2} pan={:?}", self.label, to, self.pan);
    }

    /// Change the zoom keeping the image point under `anchor` (from the viewport center)
    /// still.
    fn apply_zoom(&mut self, zoom: f32, anchor: egui::Vec2) {
        let zoom = zoom.clamp(0.02, self.max_zoom);
        self.pan = zoomed_pan(self.pan, self.zoom, zoom, anchor);
        self.zoom = zoom;
    }

    /// Advance the zoom animation; true while it runs.
    fn step_animation(&mut self) -> bool {
        let Some(animation) = self.animation else {
            return false;
        };
        let progress = (animation.started.elapsed().as_secs_f32() / ANIMATION.as_secs_f32()).min(1.0);
        // Ease out (cubic), interpolated in log space so every step feels the same.
        let eased = 1.0 - (1.0 - progress).powi(3);
        let zoom = animation.from * (animation.to / animation.from).powf(eased);
        self.apply_zoom(if progress >= 1.0 { animation.to } else { zoom }, animation.anchor);
        if progress >= 1.0 {
            self.animation = None;
            log::debug!("{} reraster scale={:.2}", self.label, self.zoom);
            return false;
        }
        true
    }

    /// The natural size in points at zoom 1.
    fn natural(&self, pixels_per_point: f32) -> Option<egui::Vec2> {
        match &self.content {
            Content::Vector(vector) => {
                let (width, height) = vector.document.size();
                Some(egui::vec2(width, height))
            }
            Content::Raster(raster) => {
                let full = &raster.levels[0];
                Some(egui::vec2(full.width as f32, full.height as f32) / pixels_per_point)
            }
            _ => None,
        }
    }

    fn receive(&mut self, ctx: &egui::Context) {
        while let Ok(done) = self.receiver.try_recv() {
            match done {
                Done::Vector(document) => {
                    let pool = TilePool::new(document.clone(), self.sender.clone(), ctx.clone());
                    self.content = Content::Vector(VectorContent::new(document, pool));
                }
                Done::Base(base) => {
                    if let Content::Vector(vector) = &mut self.content {
                        vector.base = Some(upload(ctx, "image-view-base", &base, egui::TextureOptions::LINEAR));
                    }
                }
                Done::Raster(levels) => {
                    let textures = vec![None; levels.len()];
                    self.content = Content::Raster(RasterContent {
                        levels,
                        textures,
                        nearest: None,
                    });
                }
                Done::Animated => self.content = Content::Animated,
                Done::Failed(error) => self.content = Content::Failed(error),
                Done::Tile(key, raster) => {
                    if let Content::Vector(vector) = &mut self.content {
                        vector.pool.delivered(&key);
                        let texture = upload(ctx, "image-view-tile", &raster, egui::TextureOptions::LINEAR);
                        vector.insert(key, texture, self.frame);
                    }
                }
            }
        }
    }

    /// Paint the image in `viewport` and handle zoom and pan when `interactive`.
    pub(crate) fn show(&mut self, ui: &mut egui::Ui, viewport: egui::Rect, interactive: bool) -> ViewResponse {
        self.frame += 1;
        let ctx = ui.ctx().clone();
        self.receive(&ctx);
        let pixels_per_point = ctx.pixels_per_point();
        let mut response = ViewResponse::default();
        let Some(natural) = self.natural(pixels_per_point) else {
            match &self.content {
                Content::Failed(error) => {
                    ui.painter().text(
                        viewport.center(),
                        egui::Align2::CENTER_CENTER,
                        error,
                        egui::FontId::proportional(13.0),
                        ui.visuals().error_fg_color,
                    );
                }
                Content::Loading => {
                    let spinner = egui::Rect::from_center_size(viewport.center(), egui::vec2(24.0, 24.0));
                    ui.put(spinner, egui::Spinner::new());
                }
                _ => {}
            }
            return response;
        };
        self.max_zoom = if self.is_vector() { 64.0 } else { 32.0 };
        let interaction = ui.interact(
            viewport,
            ui.scope_id().with("image-view"),
            egui::Sense::click_and_drag(),
        );
        if interactive {
            self.handle_input(ui, &interaction, viewport);
        }
        let animating = self.step_animation();
        if self.fit && !animating {
            let cap = if self.is_vector() { self.max_zoom } else { 1.0 };
            self.zoom = (viewport.width() / natural.x)
                .min(viewport.height() / natural.y)
                .min(cap);
            self.pan = egui::Vec2::ZERO;
        }
        self.clamp_pan(viewport, natural);
        response.clicked = interactive && interaction.clicked();
        // Tiles are rendered for the zoom a gesture ends at, never for the frames between.
        let quiet = match self.direct_change {
            Some(changed) if changed.elapsed() < SURFACE_SETTLE => {
                ctx.request_repaint_after(SURFACE_SETTLE);
                false
            }
            _ => {
                if self.direct_change.take().is_some() {
                    log::debug!("{} reraster scale={:.2}", self.label, self.zoom);
                }
                true
            }
        };
        if animating {
            ctx.request_repaint();
        }
        let image_rect = image_rect_for(self.zoom, self.pan, viewport, natural, pixels_per_point);
        // Render for where the zoom is heading: an animation's end is known from its
        // first frame, so its tiles render while it plays.
        let target = self.animation.map(|animation| {
            let zoom = animation.to.clamp(0.02, self.max_zoom);
            let pan = zoomed_pan(self.pan, self.zoom, zoom, animation.anchor);
            let pan = clamped_pan(pan, zoom, viewport, natural);
            (zoom, image_rect_for(zoom, pan, viewport, natural, pixels_per_point))
        });
        let painter = ui.painter().with_clip_rect(viewport);
        let frame = self.frame;
        let zoom = self.zoom;
        match &mut self.content {
            Content::Vector(vector) => {
                vector.paint(&painter, viewport, image_rect, pixels_per_point, frame);
                match target {
                    Some((zoom, rect)) => {
                        vector.request(viewport, rect, pixels_per_point, zoom * pixels_per_point, false)
                    }
                    None if quiet => {
                        vector.request(viewport, image_rect, pixels_per_point, zoom * pixels_per_point, true)
                    }
                    None => {}
                }
            }
            Content::Raster(raster) => paint_raster(&ctx, raster, &painter, image_rect, zoom),
            _ => {}
        }
        response
    }

    fn handle_input(&mut self, ui: &egui::Ui, interaction: &egui::Response, viewport: egui::Rect) {
        if interaction.dragged() {
            self.pan += interaction.drag_delta();
            self.fit = false;
            log::debug!("{} pan={:?}", self.label, self.pan);
        }
        let Some(pointer) = interaction.hover_pos() else {
            return;
        };
        let anchor = pointer - viewport.center();
        let (notches, surface, pinch) = ui.ctx().input_mut(|input| {
            let mut notches = 0.0;
            let mut surface = 0.0;
            for event in &input.events {
                if let egui::Event::MouseWheel { unit, delta, .. } = event {
                    match unit {
                        egui::MouseWheelUnit::Line | egui::MouseWheelUnit::Page => notches += delta.y,
                        egui::MouseWheelUnit::Point => surface += delta.y,
                    }
                }
            }
            // The wheel zooms the image: nothing behind it may scroll with it.
            input.smooth_scroll_delta = egui::Vec2::ZERO;
            (notches, surface, input.zoom_delta())
        });
        if notches != 0.0 {
            // Notches add up while an animation runs, as in Loupe.
            self.animate_to(self.target_zoom() * WHEEL_STEP.powf(notches), anchor);
        }
        let factor = pinch * SURFACE_STEP.powf(surface);
        if (factor - 1.0).abs() > 0.0001 {
            self.animation = None;
            self.fit = false;
            self.apply_zoom(self.zoom * factor, anchor);
            self.direct_change = Some(Instant::now());
            log::debug!("{} zoom scale={:.2} pan={:?}", self.label, self.zoom, self.pan);
        }
    }

    fn clamp_pan(&mut self, viewport: egui::Rect, natural: egui::Vec2) {
        self.pan = clamped_pan(self.pan, self.zoom, viewport, natural);
    }
}

/// The pan that keeps the image point under `anchor` (from the viewport center) still
/// when the zoom goes from `from` to `to`.
fn zoomed_pan(pan: egui::Vec2, from: f32, to: f32, anchor: egui::Vec2) -> egui::Vec2 {
    if from > 0.0 {
        anchor - (anchor - pan) * (to / from)
    } else {
        pan
    }
}

/// Keep at least a quarter of the viewport covered by the image.
fn clamped_pan(pan: egui::Vec2, zoom: f32, viewport: egui::Rect, natural: egui::Vec2) -> egui::Vec2 {
    let reach = ((natural * zoom + viewport.size()) / 2.0 - viewport.size() / 4.0).max(egui::Vec2::ZERO);
    egui::vec2(pan.x.clamp(-reach.x, reach.x), pan.y.clamp(-reach.y, reach.y))
}

/// The image rectangle, its corner snapped to the device pixel grid so tiles land on
/// whole pixels.
fn image_rect_for(
    zoom: f32,
    pan: egui::Vec2,
    viewport: egui::Rect,
    natural: egui::Vec2,
    pixels_per_point: f32,
) -> egui::Rect {
    let size = natural * zoom;
    let min = viewport.center() + pan - size / 2.0;
    let snap = |value: f32| (value * pixels_per_point).round() / pixels_per_point;
    egui::Rect::from_min_size(egui::pos2(snap(min.x), snap(min.y)), size)
}

fn upload(ctx: &egui::Context, name: &str, raster: &Raster, options: egui::TextureOptions) -> egui::TextureHandle {
    let image = egui::ColorImage::from_rgba_unmultiplied([raster.width as usize, raster.height as usize], &raster.rgba);
    ctx.load_texture(name, image, options)
}

fn paint_raster(
    ctx: &egui::Context,
    raster: &mut RasterContent,
    painter: &egui::Painter,
    image_rect: egui::Rect,
    zoom: f32,
) {
    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    // `zoom` is device pixels per image pixel for raster images.
    if zoom >= NEAREST_FROM {
        let texture = raster.nearest.get_or_insert_with(|| {
            upload(
                ctx,
                "image-view-nearest",
                &raster.levels[0],
                egui::TextureOptions::NEAREST,
            )
        });
        painter.image(texture.id(), image_rect, uv, egui::Color32::WHITE);
        return;
    }
    // The smallest level still at least as large as the screen size.
    let shown_width = raster.levels[0].width as f32 * zoom;
    let level = raster
        .levels
        .iter()
        .rposition(|level| level.width as f32 >= shown_width * 0.999)
        .unwrap_or(0);
    let texture = raster.textures[level].get_or_insert_with(|| {
        upload(
            ctx,
            "image-view-level",
            &raster.levels[level],
            egui::TextureOptions::LINEAR,
        )
    });
    painter.image(texture.id(), image_rect, uv, egui::Color32::WHITE);
}

#[cfg(test)]
mod tests;
