//! Split editor/preview layout with synchronized scrolling.

use crate::app::MdViewApp;
use crate::split_sync::{keep_leader_at_end, lock_error, sync_frame};
use crisol::egui;

impl MdViewApp {
    /// Paint the active tab as an editor and preview split.
    pub(crate) fn show_split(&mut self, ui: &mut egui::Ui, index: usize) {
        let theme = mdview_theme::Theme::for_id(self.effective_theme);
        let light = self.theme == mdview_theme::ThemeMode::Light;
        let mut ratio = self
            .tabs
            .tabs()
            .get(index)
            .map(|tab| tab.split_ratio.clamp(0.2, 0.8))
            .unwrap_or(0.5);
        let width = ui.available_width().max(320.0);
        let height = ui.available_height().max(200.0);
        let menu_open = self.keyboard_menu.open || self.math_editor.is_some();
        let mut preview_output = None;
        let mut math_open = None;
        let t = crate::editor_pane::format_labels(&self.translations, self.lang);

        if width < 620.0 {
            let handle_height = 6.0;
            let preview_height = (height * ratio).clamp(120.0, height - 120.0);
            let editor_height = (height - preview_height - handle_height).max(80.0);
            ui.allocate_ui_with_layout(
                egui::vec2(width, editor_height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    if let Some(tab) = self.tabs.tab_mut(index) {
                        tab.editor.set_split_mode(true);
                        tab.editor.set_ignore_input(menu_open);
                        math_open =
                            crate::editor_pane::show_editor_pane(ui, &mut tab.editor, &mut self.icons, &t, menu_open);
                    }
                },
            );
            let handle = ui.allocate_response(egui::vec2(width, handle_height), egui::Sense::drag());
            paint_divider(ui, &handle, true);
            if handle.dragged() {
                ratio = (ratio - handle.drag_delta().y / height).clamp(0.2, 0.8);
                if let Some(tab) = self.tabs.tab_mut(index) {
                    tab.split_ratio = ratio;
                }
            }
            ui.allocate_ui_with_layout(
                egui::vec2(width, preview_height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    preview_output = self.preview_pane(ui, index, &theme, light);
                },
            );
        } else {
            let handle_width = 6.0;
            let preview_width = (width * ratio).clamp(200.0, width - 200.0);
            let editor_width = (width - preview_width - handle_width).max(160.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.allocate_ui_with_layout(
                    egui::vec2(editor_width, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        if let Some(tab) = self.tabs.tab_mut(index) {
                            tab.editor.set_split_mode(true);
                            tab.editor.set_ignore_input(menu_open);
                            math_open = crate::editor_pane::show_editor_pane(
                                ui,
                                &mut tab.editor,
                                &mut self.icons,
                                &t,
                                menu_open,
                            );
                        }
                    },
                );
                let handle = ui.allocate_response(egui::vec2(handle_width, height), egui::Sense::drag());
                paint_divider(ui, &handle, false);
                if handle.dragged() {
                    ratio = (ratio - handle.drag_delta().x / width).clamp(0.2, 0.8);
                    if let Some(tab) = self.tabs.tab_mut(index) {
                        tab.split_ratio = ratio;
                    }
                }
                ui.allocate_ui_with_layout(
                    egui::vec2(preview_width, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        preview_output = self.preview_pane(ui, index, &theme, light);
                    },
                );
            });
        }

        self.sync_split_scroll(ui.ctx(), index, {
            let hover = ui.ctx().input(|input| input.pointer.hover_pos());
            let (editor_rect, preview_rect) = self
                .tabs
                .tabs()
                .get(index)
                .map(|tab| (tab.editor.viewport_rect(), tab.preview.viewport_rect()))
                .unwrap_or((egui::Rect::NOTHING, egui::Rect::NOTHING));
            match hover {
                Some(position) if editor_rect.contains(position) => Some(Pane::Editor),
                Some(position) if preview_rect.contains(position) => Some(Pane::Preview),
                _ => None,
            }
        });

        if let Some((editor, open)) = math_open {
            self.open_math_editor(editor, open);
        }
        if let Some(output) = preview_output {
            if let Some(lightbox) = output.lightbox.clone() {
                log::debug!("lightbox open alt={}", lightbox.alt);
                self.lightbox = Some(crate::lightbox::LightboxState::new(lightbox.request, lightbox.alt));
            }
            self.handle_preview_output(output, ui.ctx());
        }
    }

    /// Keep the follower pane locked to the pane the user scrolled last.
    ///
    /// egui applies wheel and scrollbar input at the end of a scroll area's frame, so
    /// the leader's stored offset is what it paints next frame. Setting the follower's
    /// offset now makes both panes paint matching positions in that same frame.
    fn sync_split_scroll(&mut self, ctx: &egui::Context, index: usize, hovered: Option<Pane>) {
        if !self.prefs.get().editor.sync_scroll {
            return;
        }
        let Some(tab) = self.tabs.tab_mut(index) else {
            return;
        };
        let editor_scrolled = tab.editor.take_user_scroll();
        let preview_scrolled = tab.preview.take_user_scroll();
        if tab.editor.is_at_end() && tab.editor.scrolling_recently(std::time::Duration::from_millis(350)) {
            log::debug!(
                "editor scroll end mode=split wrap={} offset={:.1} max={:.1} clearance={:.1}",
                tab.editor.status().wrap,
                tab.editor.scroll_offset(),
                tab.editor.max_scroll_offset(),
                tab.editor.bottom_clearance()
            );
        }
        let source = choose_source(editor_scrolled, preview_scrolled, hovered);
        let revision = tab.editor.document().revision();
        let edited = tab.sync_revision.replace(revision).is_some_and(|last| last != revision);
        let previous_leader = tab.sync_leader;
        tab.sync_leader = follow_leader(source, tab.sync_leader, edited);
        let Some(leader) = tab.sync_leader else {
            tab.sync_leader_at_end = false;
            return;
        };
        let leader_max = match leader {
            Pane::Editor => tab.editor.max_scroll_offset(),
            Pane::Preview => tab.preview.max_scroll_offset(),
        };
        let leader_at_end = match leader {
            Pane::Editor => tab.editor.is_at_end(),
            Pane::Preview => tab.preview.is_at_end(),
        };
        // A re-layout (zoom, resize, wrap, late media) changes the maximum; an explicit
        // jump such as Ctrl+Home changes the offset but not the maximum. Only re-pin the
        // leader to the end when the end itself moved, otherwise a jump to the top would
        // be pulled back to the end by the sticky-end rule.
        let max_changed = (leader_max - tab.sync_leader_max).abs() > 0.5;
        if previous_leader != Some(leader) || source.is_some() {
            tab.sync_leader_at_end = leader_at_end;
            tab.sync_leader_max = leader_max;
        }
        if edited {
            tab.sync_leader_at_end = false;
        }
        if tab.sync_leader_at_end && !leader_at_end && source.is_none() && !edited {
            if max_changed
                && keep_leader_at_end(
                    &mut tab.editor,
                    &mut tab.preview,
                    leader,
                    tab.sync_leader_at_end,
                    source,
                    edited,
                )
            {
                tab.sync_leader_max = leader_max;
                ctx.request_repaint();
                return;
            }
            tab.sync_leader_at_end = false;
        }
        tab.sync_leader_at_end = leader_at_end;
        tab.sync_leader_max = leader_max;
        let moved = sync_frame(ctx, &mut tab.editor, &mut tab.preview, source, leader);
        let overshoots = tab.editor.overshoot_paints() + tab.preview.overshoot_paints();
        if overshoots > tab.sync_overshoots {
            log::debug!(
                "split overshoot paints={} editor={} preview={}",
                overshoots - tab.sync_overshoots,
                tab.editor.overshoot_paints(),
                tab.preview.overshoot_paints()
            );
            tab.sync_overshoots = overshoots;
        }
        // Report the lock once the panes come to rest, for E2E and field diagnostics.
        let active = moved || source.is_some();
        if tab.sync_active && !active {
            log::debug!(
                "split settled leader={leader:?} error={:.2} zoom={:.2} editor={:.2}/{:.2} preview={:.2}/{:.2}",
                lock_error(&tab.editor, &tab.preview, leader).unwrap_or(f32::NAN),
                ctx.zoom_factor(),
                tab.editor.scroll_offset(),
                tab.editor.max_scroll_offset(),
                tab.preview.scroll_offset(),
                tab.preview.max_scroll_offset()
            );
        }
        tab.sync_active = active;
    }

    fn preview_pane(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        theme: &mdview_theme::Theme,
        light: bool,
    ) -> Option<mdview_render::PreviewOutput> {
        if self
            .tabs
            .tabs()
            .get(index)
            .is_some_and(crate::tabs::DocumentTab::is_table)
        {
            self.show_grid_pane(ui, index);
            return None;
        }
        let base = self
            .tabs
            .tabs()
            .get(index)
            .and_then(|tab| tab.editor.document().path())
            .and_then(std::path::Path::parent)
            .map(std::path::Path::to_path_buf);
        let edit_label = self.t("Edit equation");
        let copy_label = self.t("Copy");
        let tab = self.tabs.tab_mut(index)?;
        tab.ensure_preview();
        tab.preview.set_math_edit_label(&edit_label);
        tab.preview.set_copy_label(&copy_label);
        tab.preview.set_reading_style(
            self.prefs.get().reading.margins(),
            self.prefs.get().reading.typography(),
        );
        Some(
            tab.preview
                .show_with_media(ui, &tab.preview_source, theme, light, base, &mut self.media),
        )
    }
}

fn paint_divider(ui: &egui::Ui, response: &egui::Response, horizontal: bool) {
    let color = ui.visuals().widgets.inactive.bg_stroke.color;
    let rect = response.rect;
    if horizontal {
        let y = rect.center().y;
        ui.painter().line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            egui::Stroke::new(1.0, color),
        );
    } else {
        let x = rect.center().x;
        ui.painter().line_segment(
            [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
            egui::Stroke::new(1.0, color),
        );
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(if horizontal {
            egui::CursorIcon::ResizeVertical
        } else {
            egui::CursorIcon::ResizeHorizontal
        });
    }
}

/// Pick one scroll source per frame. Both scrolled: the hovered pane wins, then the editor.
pub(crate) fn choose_source(editor_scrolled: bool, preview_scrolled: bool, hovered: Option<Pane>) -> Option<Pane> {
    match (editor_scrolled, preview_scrolled) {
        (true, true) => Some(hovered.unwrap_or(Pane::Editor)),
        (true, false) => Some(Pane::Editor),
        (false, true) => Some(Pane::Preview),
        (false, false) => None,
    }
}

/// Which pane drove the scroll in a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pane {
    Editor,
    Preview,
}

/// The pane whose offset drives the other one this frame.
///
/// A pane scrolled by the user this frame leads; otherwise the last leader keeps
/// leading, so the follower re-locks after re-layouts (zoom, split resize, media
/// measured late) instead of drifting. An edit makes the editor lead, so preview
/// re-layouts never move the editor under the cursor while typing.
pub(crate) fn follow_leader(source: Option<Pane>, sticky: Option<Pane>, edited: bool) -> Option<Pane> {
    match (source, edited) {
        (Some(pane), _) => Some(pane),
        (None, true) => Some(Pane::Editor),
        (None, false) => sticky,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_scrolling_pane_wins() {
        assert_eq!(choose_source(true, false, None), Some(Pane::Editor));
        assert_eq!(choose_source(false, true, None), Some(Pane::Preview));
        assert_eq!(choose_source(false, false, None), None);
    }

    #[test]
    fn the_hovered_pane_wins_when_both_scroll() {
        assert_eq!(choose_source(true, true, Some(Pane::Preview)), Some(Pane::Preview));
        assert_eq!(choose_source(true, true, Some(Pane::Editor)), Some(Pane::Editor));
        assert_eq!(choose_source(true, true, None), Some(Pane::Editor));
    }

    #[test]
    fn a_thousand_scroll_pairs_do_not_oscillate() {
        // Each simulated frame has at most one user-initiated scroll; applying the other
        // direction is programmatic and therefore cannot create a new source in the next frame.
        let mut last = None;
        for frame in 0..1_000 {
            let editor = frame % 2 == 0;
            let preview = !editor;
            let source = choose_source(editor, preview, None);
            let expected = if editor { Pane::Editor } else { Pane::Preview };
            assert_eq!(source, Some(expected));
            assert_ne!(source, last);
            last = source;
        }
    }

    #[test]
    fn the_last_leader_keeps_leading_between_scrolls() {
        assert_eq!(follow_leader(None, Some(Pane::Editor), false), Some(Pane::Editor));
        assert_eq!(follow_leader(None, Some(Pane::Preview), false), Some(Pane::Preview));
        assert_eq!(follow_leader(None, None, false), None);
        assert_eq!(
            follow_leader(Some(Pane::Preview), Some(Pane::Editor), false),
            Some(Pane::Preview)
        );
        assert_eq!(
            follow_leader(Some(Pane::Editor), Some(Pane::Preview), false),
            Some(Pane::Editor)
        );
    }

    #[test]
    fn an_edit_hands_the_lead_to_the_editor() {
        assert_eq!(follow_leader(None, Some(Pane::Preview), true), Some(Pane::Editor));
        assert_eq!(follow_leader(None, None, true), Some(Pane::Editor));
        assert_eq!(
            follow_leader(Some(Pane::Preview), Some(Pane::Preview), true),
            Some(Pane::Preview)
        );
    }
}
