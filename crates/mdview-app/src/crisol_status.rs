//! The status bar: file, save state, position, and format of the active document.

use crisol::egui;
use mdview_ui::ViewMode;

use crate::app::MdViewApp;

/// Rules and gaps around one status cell, in points.
const CELL_CHROME: f32 = 22.0;
/// Average width of a character of the small font, used to shorten the path.
const SMALL_CHAR: f32 = 6.3;

impl MdViewApp {
    pub(crate) fn crisol_status_bar(&mut self, ui: &mut egui::Ui) {
        let tab = self.tabs.active();
        let document = tab.editor.document();
        let status = tab.editor.status();
        let viewer = tab.viewer_name();
        let has_file = document.path().is_some();
        let full_path = document.path().map_or_else(
            || {
                self.t(if tab.shows_welcome() {
                    "No file open"
                } else {
                    "Untitled"
                })
            },
            |path| path.display().to_string(),
        );
        // Inside the workspace the path from its root says the same in less space.
        let short_path = document
            .path()
            .zip(self.workspace.as_ref())
            .and_then(|(path, workspace)| path.strip_prefix(workspace.root()).ok())
            .map_or_else(|| full_path.clone(), |path| path.display().to_string());

        let mut left = Vec::new();
        if let Some(viewer) = viewer {
            left.push(viewer.to_owned());
        } else if document.is_dirty() {
            left.push(self.t("Modified"));
        } else if has_file {
            left.push(self.t("Saved"));
        }
        // The cursor is not on screen in reading view.
        if viewer.is_none() && tab.mode != ViewMode::View && !tab.shows_welcome() {
            left.push(format!(
                "{} {}, {} {}",
                self.t("Ln"),
                status.line + 1,
                self.t("Col"),
                status.column + 1
            ));
            if status.selection_chars > 0 {
                left.push(format!("{} {}", self.t("Sel"), status.selection_chars));
            }
        }

        // From the right edge inward.
        let mut right = Vec::new();
        if viewer.is_some() {
            let extension = document
                .path()
                .and_then(|path| path.extension())
                .and_then(|extension| extension.to_str())
                .map(str::to_uppercase)
                .unwrap_or_default();
            right.push(crisol::StatusItem::new(extension));
        } else if !tab.shows_welcome() {
            if tab.is_markdown() && !tab.is_large() {
                let words = self.outline.words;
                let unit = self.t(if words == 1 { "word" } else { "words" });
                right.push(crisol::StatusItem::new(format!("{words} {unit}")));
            }
            right.push(crisol::StatusItem::new(status.language.clone()));
            right.push(crisol::StatusItem::new(status.encoding.label()));
            right.push(crisol::StatusItem::new(status.eol.label()));
            right.push(crisol::StatusItem::new(self.indentation_label(status.indentation)));
            if status.wrap {
                right.push(crisol::StatusItem::new(self.t("Wrap")));
            }
        }
        if status.large_mode {
            right.insert(0, crisol::StatusItem::new(self.t("Large file")).warning());
        }

        let panel = ui.clip_rect();
        let content = egui::Rect::from_min_max(
            egui::pos2(panel.left() + 5.0, panel.top()),
            egui::pos2((panel.right() - 5.0).max(panel.left() + 5.0), panel.bottom()),
        );
        let font = egui::TextStyle::Small.resolve(ui.style());
        let cell = |text: &str| {
            ui.painter()
                .layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::PLACEHOLDER)
                .size()
                .x
                + CELL_CHROME
        };
        let fixed: f32 = left.iter().map(|text| cell(text)).sum();
        let widths: Vec<f32> = right.iter().map(|item| cell(&item.text)).collect();
        let (kept, room) = fit_right(content.width() - fixed, &widths);
        right.truncate(kept);
        let path = crisol::ellipsize_start(&short_path, ((room - CELL_CHROME) / SMALL_CHAR).max(8.0) as usize);
        let mut items = vec![crisol::StatusItem::new(path).tooltip(full_path)];
        items.extend(left.into_iter().map(crisol::StatusItem::new));
        ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
            crisol::show_status_bar(ui, &items, &right);
        });
    }

    fn indentation_label(&self, indentation: mdview_model::Indentation) -> String {
        if indentation.use_tabs {
            self.t("Tabs")
        } else {
            format!("{}: {}", self.t("Spaces"), indentation.width)
        }
    }
}

/// How many right-hand cells fit while the path keeps a readable width, and that width.
/// The least useful cells come last, so they go first.
fn fit_right(available: f32, widths: &[f32]) -> (usize, f32) {
    const PATH: f32 = 140.0;
    let mut kept = widths.len();
    loop {
        let room = available - widths[..kept].iter().sum::<f32>();
        if room >= PATH || kept == 0 {
            return (kept, room);
        }
        kept -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::fit_right;

    #[test]
    fn a_narrow_status_bar_drops_cells_instead_of_overlapping_them() {
        let widths = [80.0, 60.0, 40.0, 70.0];
        assert_eq!(fit_right(800.0, &widths), (4, 550.0));
        assert_eq!(fit_right(330.0, &widths), (3, 150.0));
        assert_eq!(fit_right(100.0, &widths), (0, 100.0));
    }
}
