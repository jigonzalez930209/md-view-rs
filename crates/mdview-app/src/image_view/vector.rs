//! SVG painting by tiles.
//!
//! The approach follows GNOME Loupe's tiled renderer, tuned for resvg:
//! - Tiles of the visible region at the exact device scale, plus a preload ring of a
//!   third of the viewport on every side (Loupe), visible tiles first, nearest the middle
//!   first. A new request replaces the queue, so a fast gesture drops stale work.
//! - Tiles are 256 px and render on every core. resvg's cost grows with the pixels it
//!   fills (about 15 ms for 320x320 and 230 ms for 1280x840 on a dense chart), so
//!   medium tiles in parallel beat Loupe's viewport-sized ones, which suit librsvg.
//! - Painting puts the base layer first, then cached tiles from the worst-matching scale
//!   to the best, so a zoom shows the GPU-scaled old tiles until the exact ones land.

use std::collections::HashMap;
use std::sync::Arc;

use crisol::egui;
use mdview_media::SvgDocument;

use super::worker::{TileKey, TilePool};

/// Tile side in device pixels.
const TILE: i64 = 256;
/// GPU memory for tiles, in bytes.
const TILE_BUDGET: usize = 384 * 1024 * 1024;

pub(super) struct VectorContent {
    pub document: Arc<SvgDocument>,
    /// A low-resolution render of the whole document, under the tiles.
    pub base: Option<egui::TextureHandle>,
    pub pool: TilePool,
    tiles: HashMap<TileKey, (egui::TextureHandle, u64)>,
    /// Visible tiles at the requested scale not rendered yet.
    pub missing: usize,
}

impl VectorContent {
    pub(super) fn new(document: Arc<SvgDocument>, pool: TilePool) -> Self {
        Self {
            document,
            base: None,
            pool,
            tiles: HashMap::new(),
            missing: usize::MAX,
        }
    }

    pub(super) fn insert(&mut self, key: TileKey, texture: egui::TextureHandle, frame: u64) {
        self.tiles.insert(key, (texture, frame));
        let bytes = |key: &TileKey| key.width as usize * key.height as usize * 4;
        let mut total: usize = self.tiles.keys().map(bytes).sum();
        if total <= TILE_BUDGET {
            return;
        }
        let mut ages: Vec<_> = self
            .tiles
            .iter()
            .filter(|(_, (_, used))| *used + 1 < frame)
            .map(|(key, (_, used))| (*used, *key))
            .collect();
        ages.sort_unstable_by_key(|(used, _)| *used);
        for (_, key) in ages {
            if total <= TILE_BUDGET {
                break;
            }
            total -= bytes(&key);
            self.tiles.remove(&key);
        }
    }

    /// Paint the base layer and every cached tile over the viewport.
    pub(super) fn paint(
        &mut self,
        painter: &egui::Painter,
        viewport: egui::Rect,
        image_rect: egui::Rect,
        pixels_per_point: f32,
        frame: u64,
    ) {
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        if let Some(base) = &self.base {
            painter.image(base.id(), image_rect, uv, egui::Color32::WHITE);
        }
        let (width, _) = self.document.size();
        let zoom = image_rect.width() / width;
        let current = zoom * pixels_per_point;
        // Worst-matching scale first; more detail than needed beats less.
        let mismatch = |scale: f32| {
            let ratio = (scale / current).log2();
            if ratio >= 0.0 { ratio * 0.5 } else { -ratio }
        };
        let mut shown: Vec<(f32, TileKey, egui::Rect)> = self
            .tiles
            .keys()
            .map(|key| (mismatch(key.scale()), *key, tile_rect(key, image_rect, zoom)))
            .filter(|(_, _, rect)| rect.intersects(viewport))
            .collect();
        shown.sort_by(|left, right| right.0.total_cmp(&left.0));
        for (_, key, rect) in shown {
            if let Some((texture, used)) = self.tiles.get_mut(&key) {
                *used = frame;
                painter.image(texture.id(), rect, uv, egui::Color32::WHITE);
            }
        }
    }

    /// Ask for the tiles of `viewport` with the image at `image_rect` (possibly where an
    /// animation will end) at `scale` device pixels per unit. `resting` says the image is
    /// shown at that scale now; only then are tiles of other scales dropped.
    pub(super) fn request(
        &mut self,
        viewport: egui::Rect,
        image_rect: egui::Rect,
        pixels_per_point: f32,
        scale: f32,
        resting: bool,
    ) {
        let (width, height) = self.document.size();
        let full_width = (width * scale).ceil() as i64;
        let full_height = (height * scale).ceil() as i64;
        // The viewport and the preload ring in the requested scale's pixels.
        let view_min = (viewport.min - image_rect.min) * pixels_per_point;
        let view_max = (viewport.max - image_rect.min) * pixels_per_point;
        // The preload ring only for a resting view: mid-gesture targets change too often.
        let ring = if resting {
            (view_max - view_min) / 3.0
        } else {
            egui::Vec2::ZERO
        };
        let (preload_min, preload_max) = (view_min - ring, view_max + ring);
        let first_column = (preload_min.x.max(0.0) as i64) / TILE;
        let first_row = (preload_min.y.max(0.0) as i64) / TILE;
        let last_column = ((preload_max.x.ceil() as i64).min(full_width) + TILE - 1) / TILE;
        let last_row = ((preload_max.y.ceil() as i64).min(full_height) + TILE - 1) / TILE;
        let view_center = ((view_min + view_max) / 2.0).to_pos2();
        let mut wanted = Vec::new();
        let mut missing = 0;
        for row in first_row..last_row {
            for column in first_column..last_column {
                let (x0, y0) = (column * TILE, row * TILE);
                let x1 = (x0 + TILE).min(full_width);
                let y1 = (y0 + TILE).min(full_height);
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                let key = TileKey {
                    scale_bits: scale.to_bits(),
                    x: x0 as u32,
                    y: y0 as u32,
                    width: (x1 - x0) as u32,
                    height: (y1 - y0) as u32,
                };
                if self.tiles.contains_key(&key) {
                    continue;
                }
                let visible = (x0 as f32) < view_max.x
                    && (x1 as f32) > view_min.x
                    && (y0 as f32) < view_max.y
                    && (y1 as f32) > view_min.y;
                missing += usize::from(visible);
                let center = egui::pos2((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0);
                let order = center.distance_sq(view_center) + if visible { 0.0 } else { 1e12 };
                wanted.push((order, key));
            }
        }
        self.missing = missing;
        wanted.sort_by(|left, right| left.0.total_cmp(&right.0));
        self.pool.want(wanted.into_iter().map(|(_, key)| key).collect());
        // With the screen covered at the shown scale, other scales are only memory.
        if resting && missing == 0 {
            self.tiles.retain(|key, _| key.scale_bits == scale.to_bits());
        }
    }
}

/// Where a tile lands on screen for the image at `image_rect` and `zoom` points per unit.
fn tile_rect(key: &TileKey, image_rect: egui::Rect, zoom: f32) -> egui::Rect {
    let to_points = zoom / key.scale();
    egui::Rect::from_min_size(
        image_rect.min + egui::vec2(key.x as f32, key.y as f32) * to_points,
        egui::vec2(key.width as f32, key.height as f32) * to_points,
    )
}
