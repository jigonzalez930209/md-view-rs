//! The start page: the first actions and the recent files and folders.

use crisol::egui;
use crisol::egui::{Align2, FontId, Role, Sense, Ui, Vec2, WidgetInfo};
use mdview_i18n::Translations;

use crate::Command;

/// Width of the page's single column.
const WIDTH: f32 = 380.0;
const ROW: f32 = 28.0;
/// Recent rows per list, so the page fits the smallest window without much scrolling.
const RECENT: usize = 5;

/// Inputs of the start page.
pub struct WelcomeView<'a> {
    /// Translator.
    pub translations: &'a Translations,
    /// Active language.
    pub lang: mdview_i18n::Lang,
    /// Recent file paths, newest first.
    pub recent_files: &'a [String],
    /// Recent folder paths, newest first.
    pub recent_folders: &'a [String],
    /// Formats a `Cmd+B` style chord for the platform.
    pub shortcut: &'a dyn Fn(&str) -> String,
}

/// Draw the start page and return the chosen command.
pub fn show_welcome(ui: &mut Ui, view: &WelcomeView<'_>) -> Option<Command> {
    let t = |source: &str| view.translations.t(view.lang, source);
    let mut command = None;
    egui::ScrollArea::vertical()
        .id_salt("mdview_welcome")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let width = WIDTH.min(ui.available_width() - 24.0).max(160.0);
            let side = ((ui.available_width() - width) / 2.0).max(0.0);
            ui.add_space((ui.available_height() * 0.12).clamp(16.0, 96.0));
            ui.horizontal(|ui| {
                ui.add_space(side);
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.heading("MD View");
                    ui.weak(t("A native Markdown and text editor."));
                    ui.add_space(16.0);
                    for (label, chord, action) in [
                        ("New document", "Cmd+N", Command::New),
                        ("Open file", "Cmd+O", Command::Open),
                        ("Open folder", "Cmd+Shift+O", Command::OpenFolder),
                    ] {
                        if row(ui, &t(label), &(view.shortcut)(chord), "") {
                            command = Some(action);
                        }
                    }
                    recent(ui, &t("Recent files"), view.recent_files, |index| {
                        command = Some(Command::OpenRecent(index));
                    });
                    recent(ui, &t("Recent folders"), view.recent_folders, |index| {
                        command = Some(Command::OpenRecentWorkspace(index));
                    });
                    ui.add_space(16.0);
                    ui.label(
                        egui::RichText::new(t("You can also drop files or folders here."))
                            .small()
                            .weak(),
                    );
                });
            });
        });
    command
}

fn recent(ui: &mut Ui, title: &str, paths: &[String], mut open: impl FnMut(usize)) {
    if paths.is_empty() {
        return;
    }
    ui.add_space(16.0);
    ui.label(egui::RichText::new(title).small().strong());
    for (index, path) in paths.iter().take(RECENT).enumerate() {
        let path = std::path::Path::new(path);
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        let parent = path
            .parent()
            .map(|parent| parent.display().to_string())
            .unwrap_or_default();
        if row(ui, &name, &parent, &path.display().to_string()) {
            open(index);
        }
    }
}

/// A clickable row: the label, and a weak detail at the right that gives way to it.
fn row(ui: &mut Ui, label: &str, detail: &str, tooltip: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let visuals = ui.visuals();
    let fill = if response.hovered() || response.has_focus() {
        visuals.widgets.hovered.weak_bg_fill
    } else {
        visuals.widgets.inactive.weak_bg_fill.gamma_multiply(0.5)
    };
    ui.painter().rect_filled(rect, 5.0, fill);
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            5.0,
            egui::Stroke::new(1.5, visuals.selection.bg_fill),
            egui::StrokeKind::Inside,
        );
    }
    let used = crate::controls::paint_elided(
        ui,
        egui::pos2(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        visuals.text_color(),
        rect.width() - 20.0,
    );
    let room = rect.width() - 20.0 - used - 16.0;
    if !detail.is_empty() && room > 40.0 {
        // Keep the end of a path: its last folders tell two files apart.
        let fits = (room / 6.2) as usize;
        crate::controls::paint_elided(
            ui,
            egui::pos2(rect.right() - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            &crisol::ellipsize_start(detail, fits),
            FontId::proportional(11.5),
            visuals.weak_text_color(),
            room,
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if tooltip.is_empty() {
        response.clicked()
    } else {
        response.on_hover_text(tooltip).clicked()
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use crisol::egui;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use mdview_i18n::{LanguagePreference, Translations};

    use super::{WelcomeView, show_welcome};
    use crate::Command;

    #[test]
    fn actions_and_recent_entries_return_their_commands() {
        let picked = Rc::new(RefCell::new(Vec::new()));
        let sink = picked.clone();
        let translations = Translations::new();
        let lang = translations.lang(LanguagePreference::English);
        let files = vec!["/tmp/a/notes.md".to_owned(), "/tmp/b/todo.md".to_owned()];
        let folders = vec!["/tmp/project".to_owned()];
        let mut harness = Harness::builder()
            .with_size(egui::vec2(640.0, 560.0))
            .build_ui(move |ui| {
                let view = WelcomeView {
                    translations: &translations,
                    lang,
                    recent_files: &files,
                    recent_folders: &folders,
                    shortcut: &|chord| chord.to_owned(),
                };
                if let Some(command) = show_welcome(ui, &view) {
                    sink.borrow_mut().push(command);
                }
            });
        harness.run();
        for label in ["New document", "Open file", "Open folder", "todo.md", "project"] {
            harness.get_by_label(label).click();
            harness.run();
        }
        assert_eq!(
            picked.borrow().as_slice(),
            &[
                Command::New,
                Command::Open,
                Command::OpenFolder,
                Command::OpenRecent(1),
                Command::OpenRecentWorkspace(0),
            ]
        );
    }
}
