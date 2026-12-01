//! Edge and corner hit-testing for resizing the undecorated window.

use egui::{CursorIcon, Pos2, Rect, ResizeDirection};

/// How far into the window the resize bands reach, in points.
pub const EDGE: f32 = 6.0;

/// The resize direction for a pointer at `position` in a window spanning `rect`, or
/// `None` away from the edges. Corners take a band twice as wide.
pub fn edge_at(rect: Rect, position: Pos2) -> Option<ResizeDirection> {
    if !rect.expand(1.0).contains(position) {
        return None;
    }
    let corner = EDGE * 2.0;
    let (left, right) = (position.x - rect.left(), rect.right() - position.x);
    let (top, bottom) = (position.y - rect.top(), rect.bottom() - position.y);
    let north = top <= EDGE || (top <= corner && (left <= corner || right <= corner));
    let south = bottom <= EDGE || (bottom <= corner && (left <= corner || right <= corner));
    let west = left <= EDGE || (left <= corner && (top <= corner || bottom <= corner));
    let east = right <= EDGE || (right <= corner && (top <= corner || bottom <= corner));
    match (north, south, west, east) {
        (true, _, true, _) => Some(ResizeDirection::NorthWest),
        (true, _, _, true) => Some(ResizeDirection::NorthEast),
        (_, true, true, _) => Some(ResizeDirection::SouthWest),
        (_, true, _, true) => Some(ResizeDirection::SouthEast),
        (true, ..) => Some(ResizeDirection::North),
        (_, true, ..) => Some(ResizeDirection::South),
        (_, _, true, _) => Some(ResizeDirection::West),
        (_, _, _, true) => Some(ResizeDirection::East),
        _ => None,
    }
}

/// The cursor shown over an edge.
pub fn cursor(direction: ResizeDirection) -> CursorIcon {
    match direction {
        ResizeDirection::North => CursorIcon::ResizeNorth,
        ResizeDirection::South => CursorIcon::ResizeSouth,
        ResizeDirection::East => CursorIcon::ResizeEast,
        ResizeDirection::West => CursorIcon::ResizeWest,
        ResizeDirection::NorthEast => CursorIcon::ResizeNorthEast,
        ResizeDirection::NorthWest => CursorIcon::ResizeNorthWest,
        ResizeDirection::SouthEast => CursorIcon::ResizeSouthEast,
        ResizeDirection::SouthWest => CursorIcon::ResizeSouthWest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_edge_and_corner_resizes() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0));
        let at = |x, y| edge_at(rect, egui::pos2(x, y));
        assert_eq!(at(400.0, 1.0), Some(ResizeDirection::North));
        assert_eq!(at(400.0, 599.0), Some(ResizeDirection::South));
        assert_eq!(at(1.0, 300.0), Some(ResizeDirection::West));
        assert_eq!(at(799.0, 300.0), Some(ResizeDirection::East));
        assert_eq!(at(2.0, 2.0), Some(ResizeDirection::NorthWest));
        assert_eq!(at(799.0, 590.0), Some(ResizeDirection::SouthEast));
        assert_eq!(at(400.0, 300.0), None);
    }
}
