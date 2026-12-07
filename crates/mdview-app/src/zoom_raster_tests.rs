//! End-to-end checks of zoomed SVG rendering in the image viewer, on the GPU renderer.

use std::cell::RefCell;
use std::rc::Rc;

use crisol::egui;
use egui_kittest::Harness;

use crate::media_runtime::MediaRuntime;
use crate::viewers::{ViewerContext, ViewerInstance};

const SIZE: egui::Vec2 = egui::vec2(600.0, 400.0);

/// A 200x200 SVG: left half black, right half white, so its middle is one vertical edge.
const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200"><rect width="100" height="200" fill="#000"/><rect x="100" width="100" height="200" fill="#fff"/></svg>"##;
/// Where the wheel is used: right of the edge, so the edge stays in view as it zooms.
const POINTER: egui::Pos2 = egui::pos2(310.0, 300.0);

struct Fixture {
    harness: Harness<'static>,
    lightbox_open: Rc<RefCell<bool>>,
    _directory: tempfile::TempDir,
}

fn fixture() -> Fixture {
    let directory = tempfile::tempdir().expect("tempdir");
    let path = directory.path().join("edge.svg");
    std::fs::write(&path, SVG).expect("write svg");
    let mut viewer: Box<dyn ViewerInstance> = crate::viewers::create(&path).expect("viewer");
    let lightbox_open = Rc::new(RefCell::new(false));
    let flag = lightbox_open.clone();
    let mut media: Option<MediaRuntime> = None;
    let harness = Harness::builder().with_size(SIZE).wgpu().build_ui(move |ui| {
        let media = media.get_or_insert_with(|| MediaRuntime::new(ui.ctx()));
        media.poll(ui.ctx());
        viewer.show(
            ui,
            &mut ViewerContext {
                media,
                dark: false,
                lightbox_open: *flag.borrow(),
            },
        );
    });
    Fixture {
        harness,
        lightbox_open,
        _directory: directory,
    }
}

/// Run frames until the background rasterizer has caught up.
fn settle(harness: &mut Harness<'_>) {
    for _ in 0..40 {
        harness.step();
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
}

fn wheel_in(harness: &mut Harness<'_>, notches: usize) {
    harness.hover_at(POINTER);
    for _ in 0..notches {
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 120.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        harness.step();
    }
}

/// Device pixels across the black-to-white edge on a row above the pointer: a sharp raster is a
/// pixel or two wide; a small raster stretched by the zoom blurs over many pixels.
fn edge_width(image: &image::RgbaImage) -> usize {
    let y = image.height() / 4;
    (0..image.width())
        .map(|x| image.get_pixel(x, y)[0])
        .filter(|value| (40..=215).contains(value))
        .count()
}

#[test]
fn a_fitted_svg_renders_sharp() {
    let mut fixture = fixture();
    settle(&mut fixture.harness);
    let image = fixture.harness.render().expect("render");
    let width = edge_width(&image);
    assert!(width <= 2, "the fitted edge spans {width} px");
}

#[test]
fn a_zoomed_svg_re_rasterizes_sharp_and_the_lightbox_blocks_the_wheel() {
    let mut fixture = fixture();
    settle(&mut fixture.harness);
    // Under an open lightbox the wheel must not zoom the viewer.
    *fixture.lightbox_open.borrow_mut() = true;
    fixture.harness.hover_at(POINTER);
    settle(&mut fixture.harness);
    let before = fixture.harness.render().expect("render");
    wheel_in(&mut fixture.harness, 10);
    settle(&mut fixture.harness);
    let after = fixture.harness.render().expect("render");
    if let Ok(directory) = std::env::var("MDVIEW_SNAPSHOT_DIR") {
        before.save(format!("{directory}/before.png")).expect("save");
        after.save(format!("{directory}/after.png")).expect("save");
    }
    assert!(before.as_raw() == after.as_raw(), "the viewer moved under the lightbox");

    *fixture.lightbox_open.borrow_mut() = false;
    wheel_in(&mut fixture.harness, 25);
    settle(&mut fixture.harness);
    let image = fixture.harness.render().expect("render");
    if let Ok(directory) = std::env::var("MDVIEW_SNAPSHOT_DIR") {
        image.save(format!("{directory}/zoomed-svg.png")).expect("save");
    }
    let width = edge_width(&image);
    assert!(width <= 2, "the zoomed edge spans {width} px");
    // Without re-rasterizing, the 2x-fitted texture stretched by the zoom blurs the edge.
    assert!(before.as_raw() != image.as_raw(), "the wheel did not zoom");
}
