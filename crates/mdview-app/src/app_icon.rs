//! Runtime window icon loaded from the embedded 256×256 PNG asset.

use crisol::egui;
use mdview_media::{MediaKind, MediaRequest};

const ICON_PNG: &[u8] = include_bytes!("../../../assets/icons/256.png");

/// Decode the embedded application icon for `ViewportBuilder::with_icon`.
pub(crate) fn window_icon() -> Option<egui::IconData> {
    let mut request = MediaRequest::new(MediaKind::Image, "app-icon.png");
    request.max_width = 256;
    request.max_height = 256;
    let raster = mdview_media::load_bytes(ICON_PNG, &request).ok()?;
    Some(egui::IconData {
        rgba: raster.rgba,
        width: raster.width,
        height: raster.height,
    })
}

#[cfg(test)]
mod tests {
    use super::window_icon;

    #[test]
    fn embedded_window_icon_decodes() {
        let icon = window_icon().expect("embedded icon should decode");
        assert_eq!((icon.width, icon.height), (256, 256));
        assert_eq!(icon.rgba.len(), (256 * 256 * 4) as usize);
    }
}
