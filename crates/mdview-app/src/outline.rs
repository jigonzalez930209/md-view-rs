//! The document outline: the headings of the active Markdown document under the explorer.

use std::time::{Duration, Instant};

use crisol::egui::{self, Align2, Sense};

use crate::app::MdViewApp;
use crate::tabs::{DocumentTab, ViewMode};

/// Typing pauses this long before the headings are read again.
const DEBOUNCE: Duration = Duration::from_millis(250);
const ROW: f32 = 24.0;
/// Without a folder the panel only appears for documents worth navigating.
const MIN_ALONE: usize = 2;

/// One heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OutlineEntry {
    level: u8,
    text: String,
    /// Zero-based source line.
    line: usize,
    anchor: String,
}

/// The headings and word count of the active document.
#[derive(Default)]
pub(crate) struct Outline {
    /// Tab identity and document revision the entries come from.
    source: Option<(u64, u64)>,
    /// Newest revision seen and when, to wait for a pause while typing.
    seen: Option<((u64, u64), Instant)>,
    pub(crate) entries: Vec<OutlineEntry>,
    pub(crate) words: usize,
    /// The heading chosen last. It stays current until the user scrolls or types, because the
    /// last headings of a document cannot reach the top of the page.
    pinned: Option<usize>,
    /// The current heading in the last frame, to scroll the list only when it changes.
    shown: Option<usize>,
}

impl Outline {
    /// Read the headings again when the document changed. Returns how long to wait before
    /// calling again when a change is still settling.
    fn refresh(&mut self, tab: &mut DocumentTab) -> Option<Duration> {
        if !tab.is_markdown() || tab.is_large() || tab.is_viewer() || tab.shows_welcome() {
            *self = Self::default();
            return None;
        }
        let key = (tab.editor.identity(), tab.editor.document().revision());
        if self.source == Some(key) {
            return None;
        }
        let same_tab = self.source.is_some_and(|(identity, _)| identity == key.0);
        if same_tab {
            match self.seen {
                Some((seen, since)) if seen == key => {
                    let waited = since.elapsed();
                    if waited < DEBOUNCE {
                        return Some(DEBOUNCE - waited);
                    }
                }
                _ => {
                    self.seen = Some((key, Instant::now()));
                    return Some(DEBOUNCE);
                }
            }
        } else {
            self.shown = None;
            self.pinned = None;
        }
        let source = tab.ensure_preview();
        self.words = count_words(source);
        self.entries = mdview_markdown::parse(source)
            .headings
            .into_iter()
            .map(|heading| OutlineEntry {
                level: heading.level,
                text: heading.text,
                // Spans count lines from one.
                line: heading.span.start_line.saturating_sub(1),
                anchor: heading.anchor,
            })
            .collect();
        self.pinned = self.pinned.filter(|index| *index < self.entries.len());
        self.source = Some(key);
        None
    }
}

/// Words as a reader counts them: markers such as `#`, `-`, or `|` alone are not words.
fn count_words(source: &str) -> usize {
    source
        .split_whitespace()
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .count()
}

/// The heading that contains a zero-based source line.
fn heading_at(entries: &[OutlineEntry], line: usize) -> Option<usize> {
    entries.iter().rposition(|entry| entry.line <= line)
}

/// The zero-based source line at the top of the visible pane.
fn top_line(tab: &DocumentTab) -> usize {
    // A little below the edge, so a heading aligned with the top counts as reached.
    const REACH: f32 = 40.0;
    if tab.mode == ViewMode::Edit {
        return tab.editor.first_visible_line() + 1;
    }
    tab.preview
        .source_map()
        .line_at_offset(tab.preview.scroll_offset() + REACH)
        .map_or_else(|| tab.editor.first_visible_line(), |(line, _)| line.saturating_sub(1))
}

impl MdViewApp {
    pub(crate) fn poll_outline(&mut self, ctx: &egui::Context) {
        if let Some(wait) = self.outline.refresh(self.tabs.active_mut()) {
            ctx.request_repaint_after(wait);
        }
    }

    /// Whether the outline has something to show for the active document.
    pub(crate) fn outline_visible(&self) -> bool {
        self.prefs.get().session.outline_open && !self.outline.entries.is_empty()
    }

    /// Whether the side panel can be shown: a folder is open, or a file with an outline.
    pub(crate) fn sidebar_available(&self) -> bool {
        self.workspace.is_some()
            || (self.outline_visible()
                && self.outline.entries.len() >= MIN_ALONE
                && self.tabs.editor().document().path().is_some())
    }

    /// Draw the headings, with the one being read highlighted.
    pub(crate) fn show_outline(&mut self, ui: &mut egui::Ui) {
        let moved = ui.input(|input| {
            input.smooth_scroll_delta.y != 0.0
                || input.pointer.any_pressed()
                || input
                    .events
                    .iter()
                    .any(|event| matches!(event, egui::Event::Key { .. }))
        });
        if moved {
            self.outline.pinned = None;
        }
        let current = self
            .outline
            .pinned
            .or_else(|| heading_at(&self.outline.entries, top_line(self.tabs.active())));
        let follow = current != self.outline.shown;
        self.outline.shown = current;

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(self.t("Outline").to_uppercase())
                    .size(11.5)
                    .strong()
                    .color(ui.visuals().weak_text_color()),
            );
        });
        ui.add_space(4.0);
        let top_level = self.outline.entries.iter().map(|entry| entry.level).min().unwrap_or(1);
        let mut chosen = None;
        egui::ScrollArea::vertical()
            .id_salt("mdview_outline")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (index, entry) in self.outline.entries.iter().enumerate() {
                    let response = outline_row(ui, entry, top_level, Some(index) == current);
                    if follow && Some(index) == current {
                        response.scroll_to_me(None);
                    }
                    if response.clicked() {
                        chosen = Some(index);
                    }
                }
                ui.add_space(8.0);
            });
        if let Some(index) = chosen {
            self.go_to_heading(index, ui.ctx());
        }
    }

    fn go_to_heading(&mut self, index: usize, ctx: &egui::Context) {
        let Some(entry) = self.outline.entries.get(index).cloned() else {
            return;
        };
        log::debug!("outline go line={}", entry.line + 1);
        self.record_navigation();
        self.outline.pinned = Some(index);
        let tab = self.tabs.active_mut();
        if tab.mode != ViewMode::View {
            tab.editor.goto_line(entry.line + 1);
            tab.editor.scroll_to_line(entry.line, 0.0);
            tab.sync_leader = Some(crate::split::Pane::Editor);
        }
        if tab.mode == ViewMode::View {
            tab.preview.scroll_to_anchor(&entry.anchor);
        }
        log::debug!("outline go to line={} anchor={}", entry.line + 1, entry.anchor);
        ctx.request_repaint();
    }
}

fn outline_row(ui: &mut egui::Ui, entry: &OutlineEntry, top_level: u8, current: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, current, &entry.text));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let style = crisol::style::get(ui.ctx());
    let visuals = ui.visuals();
    let row = rect.shrink2(egui::vec2(5.0, 1.0));
    if current {
        ui.painter()
            .rect_filled(row, style.inner(), visuals.selection.bg_fill.gamma_multiply(0.55));
        let mark = egui::Rect::from_min_size(row.left_top(), egui::vec2(3.0, row.height()));
        ui.painter().rect_filled(mark, style.mark(), visuals.hyperlink_color);
    } else if response.hovered() {
        ui.painter()
            .rect_filled(row, style.inner(), visuals.widgets.hovered.weak_bg_fill);
    }
    let depth = entry.level.saturating_sub(top_level);
    let left = row.left() + 11.0 + f32::from(depth) * 13.0;
    let color = if current || depth == 0 {
        visuals.text_color()
    } else {
        visuals.text_color().gamma_multiply(0.8)
    };
    mdview_ui::paint_elided(
        ui,
        egui::pos2(left, row.center().y),
        Align2::LEFT_CENTER,
        &entry.text,
        style.font(12.5),
        color,
        row.right() - left - 6.0,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(&entry.text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mdview_model::Document;

    fn tab(text: &str) -> DocumentTab {
        let mut document = Document::untitled();
        document.insert_text(0, text);
        DocumentTab::new(document, None)
    }

    #[test]
    fn headings_words_and_the_current_section_come_from_the_document() {
        let mut outline = Outline::default();
        let mut tab = tab("# One\n\nsome - text\n\n## Two\n\nmore\n\n# Three\n");
        assert_eq!(outline.refresh(&mut tab), None);
        let titles: Vec<_> = outline
            .entries
            .iter()
            .map(|entry| (entry.level, entry.text.as_str(), entry.line))
            .collect();
        assert_eq!(titles, [(1, "One", 0), (2, "Two", 4), (1, "Three", 8)]);
        assert_eq!(outline.words, 6);
        assert_eq!(heading_at(&outline.entries, 0), Some(0));
        assert_eq!(heading_at(&outline.entries, 6), Some(1));
        assert_eq!(heading_at(&outline.entries, 99), Some(2));
    }

    #[test]
    fn typing_waits_for_a_pause_and_other_tabs_do_not() {
        let mut outline = Outline::default();
        let mut first = tab("# One\n");
        outline.refresh(&mut first);
        first.editor.document_mut().insert_text(0, "# Zero\n");
        assert!(outline.refresh(&mut first).is_some());
        assert_eq!(outline.entries.len(), 1);
        outline.seen = outline.seen.map(|(key, since)| (key, since - DEBOUNCE));
        assert_eq!(outline.refresh(&mut first), None);
        assert_eq!(outline.entries.len(), 2);
        let mut second = tab("# Other\n");
        assert_eq!(outline.refresh(&mut second), None);
        assert_eq!(outline.entries[0].text, "Other");
    }
}
