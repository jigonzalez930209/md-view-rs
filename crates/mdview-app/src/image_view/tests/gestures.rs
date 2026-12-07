//! Zoom gestures as the platform delivers them: mouse wheel notches, touchpad scrolling
//! and pinches. Each must zoom around the pointer and end on pixels identical to resvg.

use std::path::Path;
use std::time::{Duration, Instant};

use crisol::egui;
use mdview_media::SvgDocument;

use super::{Fixture, assert_matches_resvg, fixture, repository};

/// A zoom gesture split into the events a platform sends for it.
#[derive(Clone, Copy, Debug)]
enum Gesture {
    /// Mouse wheel notches (line units).
    Wheel,
    /// Two fingers scrolling on a touchpad (point units, sent continuously).
    Touchpad,
    /// Two fingers pinching on a touchpad.
    Pinch,
}

const GESTURES: [Gesture; 3] = [Gesture::Wheel, Gesture::Touchpad, Gesture::Pinch];

impl Gesture {
    /// The events of one frame, `count` frames in a row.
    fn frames(self) -> (usize, egui::Event) {
        let wheel = |unit, delta, source| egui::Event::MouseWheel {
            unit,
            delta: egui::vec2(0.0, delta),
            phase: egui::TouchPhase::Move,
            source,
            modifiers: egui::Modifiers::NONE,
        };
        match self {
            // 6 notches of 1.3x: 4.83x.
            Self::Wheel => (6, wheel(egui::MouseWheelUnit::Line, 1.0, egui::MouseWheelSource::Wheel)),
            // 40 frames of 8 points at 1.005 per point: 4.92x.
            Self::Touchpad => (
                40,
                wheel(egui::MouseWheelUnit::Point, 8.0, egui::MouseWheelSource::Trackpad),
            ),
            // 30 frames of 1.055x: 4.98x.
            Self::Pinch => (30, egui::Event::Zoom(1.055)),
        }
    }

    /// Send the gesture at `pointer`, one batch of events per 16 ms frame.
    fn send(self, fixture: &mut Fixture, pointer: egui::Pos2) {
        fixture.harness.hover_at(pointer);
        let (count, event) = self.frames();
        for _ in 0..count {
            fixture.harness.event(event.clone());
            fixture.harness.step();
            std::thread::sleep(Duration::from_millis(16));
        }
    }
}

/// The document point (user units) under `pointer`.
fn point_under(fixture: &Fixture, natural: egui::Vec2, pointer: egui::Pos2) -> egui::Vec2 {
    let view = fixture.view.borrow();
    let view = view.as_ref().expect("view");
    let min = fixture.viewport.get().center() + view.pan - natural * view.zoom / 2.0;
    (pointer - min) / view.zoom
}

fn zoom(fixture: &Fixture) -> f32 {
    fixture.view.borrow().as_ref().map_or(0.0, |view| view.zoom)
}

#[test]
fn every_zoom_gesture_zooms_around_the_pointer_and_ends_sharp() {
    let path = repository("assets/icon.svg");
    let document = SvgDocument::parse(&std::fs::read(&path).expect("read")).expect("parse");
    let (width, height) = document.size();
    let natural = egui::vec2(width, height);
    for gesture in GESTURES {
        let mut fixture = fixture(&path);
        fixture.settle();
        let viewport = fixture.viewport.get();
        // Off-center, inside the image, so a zoom around the center would move it.
        let pointer = viewport.center() + egui::vec2(60.0, -40.0);
        let before = zoom(&fixture);
        let anchored = point_under(&fixture, natural, pointer);
        gesture.send(&mut fixture, pointer);
        fixture.settle();
        let ratio = zoom(&fixture) / before;
        assert!(
            (4.5..5.5).contains(&ratio),
            "{gesture:?} zoomed {ratio:.2}x, expected about 5x"
        );
        let drift = (point_under(&fixture, natural, pointer) - anchored).length() * zoom(&fixture);
        assert!(
            drift < 1.0,
            "{gesture:?} moved the point under the pointer by {drift:.2} points"
        );
        assert_matches_resvg(&mut fixture, &document, &format!("gesture-{gesture:?}").to_lowercase());
    }
}

/// `MDVIEW_LARGE_SVG=chart.svg cargo test --release -p mdview-app benchmark_gestures -- --ignored --nocapture`
#[test]
#[ignore = "benchmark: needs MDVIEW_LARGE_SVG"]
fn benchmark_gestures() {
    use std::sync::atomic::Ordering;
    let path = std::env::var("MDVIEW_LARGE_SVG").expect("MDVIEW_LARGE_SVG");
    for gesture in GESTURES {
        let mut fixture = fixture(Path::new(&path));
        let started = Instant::now();
        fixture.settle();
        let first = started.elapsed();
        let renders = super::super::worker::RENDERS.load(Ordering::Relaxed);
        let pointer = fixture.viewport.get().center() + egui::vec2(-80.0, 30.0);
        gesture.send(&mut fixture, pointer);
        let input_done = Instant::now();
        fixture.settle();
        println!(
            "BENCH {gesture:?}: first view {first:.0?}; sharp {:.0?} after the last event; {} tile renders",
            input_done.elapsed(),
            super::super::worker::RENDERS.load(Ordering::Relaxed) - renders
        );
    }
}
