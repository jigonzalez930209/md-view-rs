//! Keep textured quads (icons, images) on whole device pixels.
//!
//! Icons are rasterized at the display's pixel size, but they are painted wherever
//! layout puts them, which at a fractional scale (zoom 110%, a 1.25 desktop factor)
//! is a fractional pixel. The GPU then samples the texture between texels and every
//! edge smears over two pixels. Text is already snapped by egui; this does the same
//! for every axis-aligned textured rectangle, including the ones crisol paints, by
//! rewriting the pass's shapes once all painting is done.

use std::sync::Arc;

use crisol::egui;

use egui::epaint::{Mesh, Shape};
use egui::{Context, LayerId, Pos2, TextureId, emath::TSTransform};

/// Register the end-of-pass snapping callback.
pub(crate) fn install(ctx: &Context) {
    ctx.on_end_pass("mdview-pixel-snap", Arc::new(|ui| snap_pass(ui.ctx())));
}

fn snap_pass(ctx: &Context) {
    let ppp = ctx.pixels_per_point();
    let layers: Vec<LayerId> = ctx.memory(|memory| memory.layer_ids().collect());
    let transforms: Vec<Option<TSTransform>> = layers
        .iter()
        .map(|&layer| ctx.layer_transform_to_global(layer))
        .collect();
    ctx.graphics_mut(|graphics| {
        for (layer, transform) in layers.iter().zip(transforms) {
            let transform = transform.unwrap_or_default();
            if transform.scaling != 1.0 {
                // A zoomed layer (a scaled canvas) has no stable pixel grid in its space.
                continue;
            }
            let Some(list) = graphics.get_mut(*layer) else {
                continue;
            };
            for index in 0..list.next_idx().0 {
                list.mutate_shape(egui::layers::ShapeIdx(index), |clipped| {
                    snap_shape(&mut clipped.shape, transform.translation, ppp);
                });
            }
        }
    });
}

fn snap_shape(shape: &mut Shape, offset: egui::Vec2, ppp: f32) {
    match shape {
        Shape::Vec(shapes) => {
            for shape in shapes {
                snap_shape(shape, offset, ppp);
            }
        }
        Shape::Mesh(mesh) if is_textured_quad(mesh) => snap_quad(Arc::make_mut(mesh), offset, ppp),
        _ => {}
    }
}

/// An axis-aligned rectangle with an image texture (not the font atlas).
fn is_textured_quad(mesh: &Mesh) -> bool {
    if mesh.texture_id == TextureId::default() || mesh.vertices.len() != 4 || mesh.indices.len() != 6 {
        return false;
    }
    let (min, max) = bounds(mesh);
    mesh.vertices.iter().all(|vertex| {
        let p = vertex.pos;
        (p.x == min.x || p.x == max.x) && (p.y == min.y || p.y == max.y)
    }) && max.x > min.x
        && max.y > min.y
}

fn bounds(mesh: &Mesh) -> (Pos2, Pos2) {
    let mut min = Pos2::new(f32::INFINITY, f32::INFINITY);
    let mut max = Pos2::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
    for vertex in &mesh.vertices {
        min = min.min(vertex.pos);
        max = max.max(vertex.pos);
    }
    (min, max)
}

/// Move the quad's corner to a device pixel and give it a whole number of pixels,
/// keeping its center where it was so the icon does not drift off its row.
fn snap_quad(mesh: &mut Mesh, offset: egui::Vec2, ppp: f32) {
    let (min, max) = bounds(mesh);
    let size_px = ((max - min) * ppp).round().max(egui::Vec2::splat(1.0));
    let center_px = (min.lerp(max, 0.5).to_vec2() + offset) * ppp;
    let new_min_px = (center_px - size_px * 0.5).round();
    let new_min = (new_min_px / ppp - offset).to_pos2();
    let new_max = new_min + size_px / ppp;
    for vertex in &mut mesh.vertices {
        vertex.pos.x = if vertex.pos.x == min.x { new_min.x } else { new_max.x };
        vertex.pos.y = if vertex.pos.y == min.y { new_min.y } else { new_max.y };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Color32, Rect, epaint::TextureId as Tex};

    fn quad(rect: Rect) -> Mesh {
        let mut mesh = Mesh::with_texture(Tex::User(7));
        mesh.add_rect_with_uv(
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        mesh
    }

    #[test]
    fn quads_land_on_whole_pixels_at_fractional_scales() {
        for ppp in [1.0_f32, 1.1, 1.25, 1.3, 1.5, 1.75] {
            let mut mesh = quad(Rect::from_min_size(Pos2::new(10.37, 20.81), egui::vec2(16.0, 16.0)));
            assert!(is_textured_quad(&mesh));
            snap_quad(&mut mesh, egui::Vec2::ZERO, ppp);
            for vertex in &mesh.vertices {
                let px = vertex.pos.to_vec2() * ppp;
                assert!((px.x - px.x.round()).abs() < 1e-3, "x {px:?} at {ppp}");
                assert!((px.y - px.y.round()).abs() < 1e-3, "y {px:?} at {ppp}");
            }
            let (min, max) = bounds(&mesh);
            assert!((((max - min).x * ppp) - (16.0 * ppp).round()).abs() < 1e-3);
        }
    }

    #[test]
    fn font_atlas_meshes_are_left_alone() {
        let mut mesh = quad(Rect::from_min_size(Pos2::new(1.3, 1.3), egui::vec2(4.0, 4.0)));
        mesh.texture_id = TextureId::default();
        assert!(!is_textured_quad(&mesh));
    }
}
