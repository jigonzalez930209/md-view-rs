//! The image view against the repository's own images, on the GPU renderer.
//!
//! Every capture is compared with a reference computed independently of the view: for
//! an SVG, `resvg` rendering the same region at the same device scale; for a raster
//! image, the source pixels (1:1) or their nearest-neighbour blocks (zoomed in). Set
//! `MDVIEW_SNAPSHOT_DIR` to keep the captures for inspection.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crisol::egui;
use egui_kittest::Harness;
use mdview_media::{MediaKind, MediaRequest, SvgDocument};

use super::ImageView;

const SIZE: egui::Vec2 = egui::vec2(640.0, 420.0);
const PIXELS_PER_POINT: f32 = 2.0;

fn repository(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

struct Fixture {
    harness: Harness<'static>,
    view: Rc<RefCell<Option<ImageView>>>,
    viewport: Rc<std::cell::Cell<egui::Rect>>,
}

fn fixture(path: &Path) -> Fixture {
    let view: Rc<RefCell<Option<ImageView>>> = Rc::default();
    let shared = view.clone();
    let viewport_cell = Rc::new(std::cell::Cell::new(egui::Rect::NOTHING));
    let record = viewport_cell.clone();
    let source = path.to_string_lossy().into_owned();
    let kind = mdview_media::image_kind_for_path(path);
    let harness = Harness::builder()
        .with_size(SIZE)
        .with_pixels_per_point(PIXELS_PER_POINT)
        .wgpu()
        .build_ui(move |ui| {
            let mut slot = shared.borrow_mut();
            let view = slot.get_or_insert_with(|| ImageView::new(ui.ctx(), MediaRequest::new(kind, source.clone())));
            let viewport = ui.max_rect();
            record.set(viewport);
            ui.painter()
                .rect_filled(viewport, 0.0, egui::Color32::from_rgb(255, 0, 255));
            view.show(ui, viewport, true);
        });
    Fixture {
        harness,
        view,
        viewport: viewport_cell,
    }
}

impl Fixture {
    /// Step until the view shows its final pixels.
    fn settle(&mut self) {
        for _ in 0..2_000 {
            self.harness.step();
            if self.view.borrow().as_ref().is_some_and(ImageView::is_settled) {
                self.harness.step();
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("the view never settled");
    }

    fn zoom(&mut self, zoom: f32) {
        if let Some(view) = self.view.borrow_mut().as_mut() {
            view.set_zoom(zoom);
            view.pan = egui::Vec2::ZERO;
        }
        self.settle();
    }

    fn capture(&mut self, name: &str) -> image::RgbaImage {
        let image = self.harness.render().expect("render");
        if let Ok(directory) = std::env::var("MDVIEW_SNAPSHOT_DIR") {
            image.save(format!("{directory}/{name}.png")).expect("save");
        }
        image
    }
}

/// The device-pixel corner of the image for a natural size and zoom, as the view snaps it.
fn image_origin(viewport: egui::Rect, natural_points: egui::Vec2, zoom: f32) -> egui::Vec2 {
    panned_origin(viewport, natural_points, zoom, egui::Vec2::ZERO)
}

/// As `image_origin`, with the image panned by `pan` points.
fn panned_origin(viewport: egui::Rect, natural_points: egui::Vec2, zoom: f32, pan: egui::Vec2) -> egui::Vec2 {
    let min = viewport.center() + pan - natural_points * zoom / 2.0;
    egui::vec2((min.x * PIXELS_PER_POINT).round(), (min.y * PIXELS_PER_POINT).round())
}

/// Mean and worst channel difference over the pixels of `viewport` where the reference
/// is opaque.
fn compare(
    capture: &image::RgbaImage,
    viewport: egui::Rect,
    reference: impl Fn(u32, u32) -> Option<[u8; 4]>,
) -> (f64, u8, usize) {
    let mut total = 0u64;
    let mut worst = 0u8;
    let mut count = 0usize;
    let inside = (viewport * PIXELS_PER_POINT).shrink(1.0);
    for (x, y, pixel) in capture.enumerate_pixels() {
        if !inside.contains(egui::pos2(x as f32 + 0.5, y as f32 + 0.5)) {
            continue;
        }
        let Some(expected) = reference(x, y) else { continue };
        if expected[3] != 255 {
            continue;
        }
        for channel in 0..3 {
            let difference = pixel[channel].abs_diff(expected[channel]);
            total += u64::from(difference);
            worst = worst.max(difference);
        }
        count += 1;
    }
    (total as f64 / (count.max(1) * 3) as f64, worst, count)
}

fn count_outliers(
    capture: &image::RgbaImage,
    viewport: egui::Rect,
    reference: &mdview_media::Raster,
    limit: u8,
) -> usize {
    let inside = (viewport * PIXELS_PER_POINT).shrink(1.0);
    capture
        .enumerate_pixels()
        .filter(|(x, y, pixel)| {
            let offset = ((y * reference.width + x) * 4) as usize;
            inside.contains(egui::pos2(*x as f32 + 0.5, *y as f32 + 0.5))
                && reference.rgba.get(offset + 3) == Some(&255)
                && (0..3).any(|channel| pixel[channel].abs_diff(reference.rgba[offset + channel]) > limit)
        })
        .count()
}

fn check_svg(path: &Path, name: &str, zooms: &[f32]) {
    let document = SvgDocument::parse(&std::fs::read(path).expect("read")).expect("parse");
    let mut fixture = fixture(path);
    fixture.settle();
    for &zoom in zooms {
        fixture.zoom(zoom);
        assert_matches_resvg(&mut fixture, &document, &format!("{name}-{:.0}", zoom * 100.0));
    }
}

/// Compare the view as it stands with resvg rendering the same region.
fn assert_matches_resvg(fixture: &mut Fixture, document: &SvgDocument, name: &str) {
    let (zoom, pan) = fixture
        .view
        .borrow()
        .as_ref()
        .map(|view| (view.zoom, view.pan))
        .expect("view");
    let (width, height) = document.size();
    let capture = fixture.capture(name);
    let origin = panned_origin(fixture.viewport.get(), egui::vec2(width, height), zoom, pan);
    let scale = zoom * PIXELS_PER_POINT;
    let reference = document
        .render_region(
            -origin.x / scale,
            -origin.y / scale,
            scale,
            capture.width(),
            capture.height(),
        )
        .expect("reference");
    if let Ok(directory) = std::env::var("MDVIEW_SNAPSHOT_DIR") {
        image::RgbaImage::from_raw(reference.width, reference.height, reference.rgba.clone())
            .expect("image")
            .save(format!("{directory}/{name}-ref.png"))
            .expect("save");
    }
    let (mean, worst, count) = compare(&capture, fixture.viewport.get(), |x, y| {
        let offset = ((y * reference.width + x) * 4) as usize;
        reference
            .rgba
            .get(offset..offset + 4)
            .map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]])
    });
    assert!(count > 1_000, "{name}: only {count} opaque pixels compared");
    // Anti-aliased curve pixels may round differently in a tile than in one full
    // render; anything visible would raise the mean or the count of strong outliers.
    let outliers = count_outliers(&capture, fixture.viewport.get(), &reference, 24);
    assert!(
        mean < 0.5 && outliers * 2_000 < count,
        "{name} (zoom {zoom}) differs from resvg: mean {mean:.2}, worst {worst}, {outliers} outliers of {count}"
    );
}

fn check_raster(path: &Path, name: &str) {
    let source = image::open(path).expect("decode").to_rgba8();
    let natural = egui::vec2(source.width() as f32, source.height() as f32) / PIXELS_PER_POINT;
    let mut fixture = fixture(path);
    fixture.settle();
    // 1:1 and zoomed past the nearest-neighbour threshold: exact source pixels.
    for zoom in [1.0, 6.0] {
        fixture.zoom(zoom);
        let capture = fixture.capture(&format!("{name}-{:.0}", zoom * 100.0));
        let origin = image_origin(fixture.viewport.get(), natural, zoom);
        let (mean, worst, count) = compare(&capture, fixture.viewport.get(), |x, y| {
            let sx = ((x as f32 - origin.x) / zoom).floor();
            let sy = ((y as f32 - origin.y) / zoom).floor();
            if sx < 0.0 || sy < 0.0 || sx >= source.width() as f32 || sy >= source.height() as f32 {
                return None;
            }
            Some(source.get_pixel(sx as u32, sy as u32).0)
        });
        assert!(count > 1_000, "{name}: only {count} pixels compared");
        assert!(
            mean < 1.0 && worst <= 12,
            "{name} at {zoom}x: mean {mean:.2}, worst {worst}"
        );
    }
    // Reduced: the box-filtered pyramid level, not sparse samples of the full image.
    fixture.zoom(0.5);
    let capture = fixture.capture(&format!("{name}-50"));
    let half = image::imageops::resize(
        &source,
        source.width() / 2,
        source.height() / 2,
        image::imageops::FilterType::Triangle,
    );
    let origin = image_origin(fixture.viewport.get(), natural, 0.5);
    let (mean, _, count) = compare(&capture, fixture.viewport.get(), |x, y| {
        let (sx, sy) = (x as i64 - origin.x as i64, y as i64 - origin.y as i64);
        (sx >= 1 && sy >= 1 && (sx as u32) + 1 < half.width() && (sy as u32) + 1 < half.height())
            .then(|| half.get_pixel(sx as u32, sy as u32).0)
    });
    assert!(count > 100, "{name} at 0.5: only {count} pixels compared");
    assert!(
        mean < 6.0,
        "{name} at 0.5x: mean {mean:.2} against an area-filtered reduction"
    );
}

#[test]
fn the_app_icon_matches_resvg_from_fit_to_deep_zoom() {
    check_svg(&repository("assets/icon.svg"), "icon", &[0.5, 1.0, 3.3, 17.0]);
}

#[test]
fn a_small_example_svg_matches_resvg_when_zoomed() {
    check_svg(
        &repository("examples/v1-workspace/media/animated/static.svg"),
        "static",
        &[1.0, 2.7, 9.0, 40.0],
    );
}

#[test]
fn a_ui_icon_stays_sharp_at_extreme_zoom() {
    check_svg(&repository("assets/ui-icons/settings.svg"), "settings", &[10.0, 64.0]);
}

/// A large real-world chart; run where the file exists with `--ignored`.
#[test]
#[ignore = "uses a file outside the repository: MDVIEW_LARGE_SVG"]
fn a_large_chart_matches_resvg_at_every_zoom() {
    let path = PathBuf::from(std::env::var("MDVIEW_LARGE_SVG").expect("MDVIEW_LARGE_SVG"));
    check_svg(&path, "large", &[0.3, 1.0, 4.0, 16.0]);
}

#[test]
fn example_raster_formats_show_exact_pixels_and_filtered_reductions() {
    for name in ["png", "jpg", "webp", "bmp", "tiff", "qoi", "tga"] {
        check_raster(
            &repository(&format!("examples/v1-workspace/media/images/sample.{name}")),
            &format!("sample-{name}"),
        );
    }
}

#[test]
fn a_large_screenshot_shows_exact_pixels() {
    check_raster(&repository("website/public/images/hero.png"), "hero");
}

#[test]
fn animated_sources_are_left_to_the_media_runtime() {
    for name in ["bounce.gif", "bounce.webp", "bounce.apng", "orbit.svg"] {
        let mut fixture = fixture(&repository(&format!("examples/v1-workspace/media/animated/{name}")));
        fixture.settle();
        assert!(
            fixture.view.borrow().as_ref().is_some_and(ImageView::is_animated),
            "{name} is animated"
        );
    }
}

#[test]
fn a_missing_file_reports_an_error_instead_of_loading_forever() {
    let mut fixture = fixture(Path::new("/nonexistent/picture.png"));
    fixture.settle();
    assert!(
        fixture
            .view
            .borrow()
            .as_ref()
            .is_some_and(|view| matches!(view.content, super::Content::Failed(_)))
    );
    let _ = MediaKind::Image;
}

/// Wheel zoom on a large chart: tiles rendered and time until every visible pixel is
/// final. Run with `--ignored --nocapture` and `MDVIEW_LARGE_SVG`.
mod gestures;
