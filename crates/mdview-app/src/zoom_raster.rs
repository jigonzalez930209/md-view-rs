//! Zoom-aware rasterization shared by the image viewer tab and the lightbox.
//!
//! A vector image is rasterized at the size it is shown, in device pixels, rounded up to
//! half-octave steps so a wheel gesture re-rasterizes a few times rather than on every
//! notch. The texture is capped in side and area, and the last texture stays on screen
//! while a sharper one renders, so zooming never flashes a spinner.

use crisol::egui;
use mdview_media::{MediaKind, MediaRequest};
use mdview_render::{MediaProvider, MediaState};

/// Longest texture side a zoomed vector image may request.
const MAX_SIDE: f32 = 8_192.0;
/// Largest texture area a zoomed vector image may request (64 MiB of RGBA).
const MAX_PIXELS: f32 = 16_777_216.0;

/// What a zoomable image shows this frame.
pub(crate) enum Shown {
    /// A texture and its logical size in points at 100%.
    Ready(egui::TextureHandle, egui::Vec2),
    /// Nothing to show yet.
    Loading,
    /// The image failed to load.
    Error(String),
}

/// Per-view state: the vector source's natural size and the texture on screen.
#[derive(Default)]
pub(crate) struct ZoomRaster {
    /// The SVG's natural size, read once; `Some(None)` when it could not be read.
    natural: Option<Option<egui::Vec2>>,
    /// The texture last shown and the logical size it was shown at.
    shown: Option<(egui::TextureHandle, egui::Vec2)>,
}

impl ZoomRaster {
    /// Forget the source (after a rename).
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    /// Whether a request is for a vector image.
    pub(crate) fn is_vector(request: &MediaRequest) -> bool {
        request.kind == MediaKind::Svg
            || mdview_media::image_kind_for_path(std::path::Path::new(&request.source)) == MediaKind::Svg
    }

    /// Resolve `base` for display at `scale` (1.0 = natural size).
    pub(crate) fn resolve(
        &mut self,
        media: &mut dyn MediaProvider,
        ctx: &egui::Context,
        base: &MediaRequest,
        scale: f32,
    ) -> (Shown, String) {
        let pixels_per_point = ctx.pixels_per_point().max(0.5);
        let natural = if Self::is_vector(base) {
            *self.natural.get_or_insert_with(|| {
                mdview_media::intrinsic_size(MediaKind::Svg, &base.source, base.base.as_deref(), base.dark)
                    .map(|(width, height)| egui::vec2(width, height))
            })
        } else {
            None
        };
        let request = match natural {
            Some(natural) => {
                let max_side = ctx.input(|input| input.max_texture_side) as f32;
                vector_request(base, natural, scale * pixels_per_point, max_side)
            }
            None => base.clone(),
        };
        let key = request.cache_key();
        let shown = match media.resolve(ctx, &request) {
            MediaState::Ready(texture) => {
                let points = natural.unwrap_or_else(|| texture.resolution_vec2() / pixels_per_point);
                self.shown = Some((texture.clone(), points));
                Shown::Ready(texture, points)
            }
            MediaState::Loading => match &self.shown {
                Some((texture, points)) => Shown::Ready(texture.clone(), *points),
                None => Shown::Loading,
            },
            MediaState::Error(error) => match &self.shown {
                // A sharper raster failed (too large); keep the one on screen.
                Some((texture, points)) => {
                    log::warn!("zoom raster failed: {error}");
                    Shown::Ready(texture.clone(), *points)
                }
                None => Shown::Error(error),
            },
        };
        (shown, key)
    }
}

/// The request that rasterizes a vector image of `natural` size at `device_scale` device
/// pixels per unit, rounded up to a half-octave step and capped in side (also by the GPU's
/// `max_side`) and area.
pub(crate) fn vector_request(
    base: &MediaRequest,
    natural: egui::Vec2,
    device_scale: f32,
    max_side: f32,
) -> MediaRequest {
    let side = MAX_SIDE.min(max_side.max(64.0));
    let step = (device_scale.max(0.05).log2() * 2.0).ceil() / 2.0;
    let quantized = 2f32.powf(step);
    let mut width = (natural.x * quantized).max(1.0);
    let mut height = (natural.y * quantized).max(1.0);
    let fit = (side / width)
        .min(side / height)
        .min((MAX_PIXELS / (width * height)).sqrt())
        .min(1.0);
    width = (width * fit).floor().max(1.0);
    height = (height * fit).floor().max(1.0);
    let mut request = base.clone();
    request.max_width = width as u32;
    request.max_height = height as u32;
    request.set_density(quantized * fit);
    request
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> MediaRequest {
        MediaRequest::new(MediaKind::Svg, "icon.svg")
    }

    #[test]
    fn vector_requests_follow_the_zoom_in_half_octave_steps() {
        let natural = egui::vec2(24.0, 24.0);
        let at_one = vector_request(&base(), natural, 1.0, 16_384.0);
        assert_eq!((at_one.max_width, at_one.max_height), (24, 24));
        // 1.1 and 1.3 share the √2 step; 3.0 rounds up to 4.
        assert_eq!(
            vector_request(&base(), natural, 1.1, 16_384.0).cache_key(),
            vector_request(&base(), natural, 1.3, 16_384.0).cache_key()
        );
        let at_three = vector_request(&base(), natural, 3.0, 16_384.0);
        assert_eq!(at_three.max_width, 96);
        assert!((at_three.density() - 4.0).abs() < 0.01);
    }

    #[test]
    fn vector_requests_are_capped_in_side_and_area() {
        let request = vector_request(&base(), egui::vec2(4_000.0, 3_000.0), 8.0, 16_384.0);
        assert!(request.max_width <= 8_192 && request.max_height <= 8_192);
        let gpu = vector_request(&base(), egui::vec2(200.0, 200.0), 12.0, 2_048.0);
        assert!(gpu.max_width <= 2_048 && gpu.max_height <= 2_048, "the GPU limit holds");
        assert!((request.max_width as f32) * (request.max_height as f32) <= MAX_PIXELS * 1.01);
    }
}

#[cfg(test)]
#[path = "zoom_raster_tests.rs"]
mod viewer_tests;
