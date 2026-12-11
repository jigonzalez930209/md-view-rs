//! Sources for zoomable image views: an SVG parsed once and rendered by region (tiles),
//! or a still raster decoded once at full resolution.
//!
//! Re-rasterizing a whole SVG for every zoom level cannot stay sharp: at high zoom the
//! full image exceeds any texture limit. Image viewers (GNOME Loupe, map widgets) render
//! only the visible region at the current scale instead; [`SvgDocument::render_region`]
//! is that primitive.

use std::sync::Arc;

use crisol::svg::tree::{self, Limits, usvg};
use resvg::tiny_skia::{Pixmap, Transform};

use crate::{MAX_IMAGE_SIDE, MAX_SOURCE_BYTES, MAX_SVG_DEPTH, MediaError, MediaRequest, Raster};

/// A parsed SVG that renders any region at any scale.
pub struct SvgDocument {
    tree: usvg::Tree,
}

impl std::fmt::Debug for SvgDocument {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (width, height) = self.size();
        formatter
            .debug_struct("SvgDocument")
            .field("width", &width)
            .field("height", &height)
            .finish()
    }
}

impl SvgDocument {
    /// Parse SVG bytes with the same guards as the preview rasterizer.
    pub fn parse(bytes: &[u8]) -> Result<Self, MediaError> {
        if bytes.is_empty() {
            return Err(MediaError::Empty);
        }
        if bytes.len() > MAX_SOURCE_BYTES {
            return Err(MediaError::TooLarge);
        }
        crate::svg::reject_unsafe_svg(bytes)?;
        let limits = Limits {
            bytes: MAX_SOURCE_BYTES,
            depth: MAX_SVG_DEPTH,
            xml_nodes: 500_000,
            embedded_bytes: 8 * 1024 * 1024,
            refuse_entity_markup: true,
            ..Limits::default()
        };
        let options = usvg::Options {
            fontdb: crate::svg::system_fonts(),
            ..usvg::Options::default()
        };
        let tree = tree::parse(bytes, &limits, &options).map_err(|error| MediaError::Svg(error.to_string()))?;
        Ok(Self { tree })
    }

    /// The natural size in user units (CSS pixels).
    pub fn size(&self) -> (f32, f32) {
        let size = self.tree.size();
        (size.width().max(1.0), size.height().max(1.0))
    }

    /// Render the region whose top-left corner is `(x, y)` in user units, at `scale`
    /// output pixels per unit, into a `width` x `height` raster. Parts of the region
    /// outside the document are transparent.
    pub fn render_region(&self, x: f32, y: f32, scale: f32, width: u32, height: u32) -> Result<Raster, MediaError> {
        if width == 0 || height == 0 || width > MAX_IMAGE_SIDE || height > MAX_IMAGE_SIDE || !scale.is_finite() {
            return Err(MediaError::TooLarge);
        }
        let mut pixmap = Pixmap::new(width, height).ok_or(MediaError::TooLarge)?;
        let transform = Transform::from_row(scale, 0.0, 0.0, scale, -x * scale, -y * scale);
        resvg::render(&self.tree, transform, &mut pixmap.as_mut());
        Ok(Raster {
            width,
            height,
            rgba: crate::svg::unpremultiply(pixmap.data()),
        })
    }

    /// Render the whole document scaled to fit `max_side` pixels on its longest side.
    pub fn render_fit(&self, max_side: u32) -> Result<Raster, MediaError> {
        let (width, height) = self.size();
        let scale = max_side.max(1) as f32 / width.max(height);
        let pixel_width = (width * scale).round().max(1.0) as u32;
        let pixel_height = (height * scale).round().max(1.0) as u32;
        self.render_region(0.0, 0.0, scale, pixel_width, pixel_height)
    }
}

/// What a zoomable view shows.
#[derive(Debug)]
pub enum ZoomSource {
    /// A still SVG: rendered in tiles at the current zoom.
    Vector(Arc<SvgDocument>),
    /// A still raster image, decoded once at up to `max_side` pixels.
    Raster(Raster),
    /// An animated image (GIF, APNG, WebP, or animated SVG): played by the media runtime.
    Animated,
}

/// Read and decode a source for a zoomable view. A still raster is decoded at full
/// resolution, downscaled only past `max_side` (the GPU texture limit).
pub fn open_zoomable(request: &MediaRequest, max_side: u32) -> Result<ZoomSource, MediaError> {
    let bytes = crate::image::read_source(request)?;
    if crate::image::looks_like_svg(&bytes) {
        let source = String::from_utf8_lossy(&bytes);
        if crate::parse_animation(&source).map_err(MediaError::Svg)?.is_some() {
            return Ok(ZoomSource::Animated);
        }
        return SvgDocument::parse(&bytes).map(|document| ZoomSource::Vector(Arc::new(document)));
    }
    let mut full = request.clone();
    full.max_width = max_side.min(MAX_IMAGE_SIDE);
    full.max_height = max_side.min(MAX_IMAGE_SIDE);
    if let Ok(Some(_)) = crate::decode_animation(&bytes, &full) {
        return Ok(ZoomSource::Animated);
    }
    crate::load_bytes(&bytes, &full).map(ZoomSource::Raster)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EDGE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><rect width="50" height="50" fill="#000"/></svg>"##;

    #[test]
    fn a_region_renders_at_its_scale_and_offset() {
        let document = SvgDocument::parse(EDGE).expect("parse");
        assert_eq!(document.size(), (100.0, 50.0));
        // Units 40..60 at 10 px per unit: the edge at unit 50 lands on pixel 100.
        let raster = document.render_region(40.0, 0.0, 10.0, 200, 10).expect("render");
        let alpha = |x: usize| raster.rgba[x * 4 + 3];
        assert_eq!(alpha(98), 255);
        assert_eq!(alpha(101), 0);
    }

    #[test]
    fn fit_renders_the_longest_side_at_the_limit() {
        let document = SvgDocument::parse(EDGE).expect("parse");
        let raster = document.render_fit(400).expect("render");
        assert_eq!((raster.width, raster.height), (400, 200));
    }

    #[test]
    fn unsafe_svg_is_refused() {
        assert!(SvgDocument::parse(br#"<svg xmlns="http://www.w3.org/2000/svg"><script/></svg>"#).is_err());
    }
}

#[cfg(test)]
mod timing {
    /// `MDVIEW_LARGE_SVG=... cargo test --release -p mdview-media timing -- --ignored --nocapture`
    #[test]
    #[ignore = "timing"]
    fn render_cost() {
        let path = std::env::var("MDVIEW_LARGE_SVG").expect("MDVIEW_LARGE_SVG");
        let bytes = std::fs::read(path).expect("read");
        let started = std::time::Instant::now();
        let document = super::SvgDocument::parse(&bytes).expect("parse");
        println!("TIMING parse {:?}", started.elapsed());
        for (scale, width, height) in [
            (0.8, 1280, 720),
            (2.0, 1280, 840),
            (6.4, 1280, 840),
            (6.4, 320, 320),
            (20.0, 1280, 840),
        ] {
            let started = std::time::Instant::now();
            for _ in 0..3 {
                document
                    .render_region(400.0, 300.0, scale, width, height)
                    .expect("render");
            }
            println!("TIMING scale {scale} {width}x{height}: {:?}", started.elapsed() / 3);
        }
    }
}
