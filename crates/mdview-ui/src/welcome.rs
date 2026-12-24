//! The start page: the first actions and the recent files and folders.

use crisol::egui;
use crisol::egui::{Align2, FontId, Rect, Role, Sense, Ui, Vec2, WidgetInfo};
use mdview_i18n::Translations;

use crate::Command;

/// Width of the page's single column.
const WIDTH: f32 = 560.0;
const ROW: f32 = 34.0;
/// Height of an action card, and the gap between cards.
const CARD: f32 = 92.0;
const GAP: f32 = 10.0;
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
pub fn show_welcome(ui: &mut Ui, icons: &mut crisol::Icons, view: &WelcomeView<'_>) -> Option<Command> {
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
                    ui.horizontal(|ui| {
                        if let Some(logo) = icons.texture_sized(ui.ctx(), "logo", 44.0) {
                            ui.add(egui::Image::new(&logo).fit_to_exact_size(Vec2::splat(44.0)));
                            ui.add_space(6.0);
                        }
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("MD View").size(24.0).strong());
                            ui.weak(t("A native Markdown and text editor."));
                        });
                    });
                    ui.add_space(20.0);
                    let actions = [
                        ("file-plus", "New document", "Cmd+N", Command::New),
                        ("files", "Open file", "Cmd+O", Command::Open),
                        ("folder-open", "Open folder", "Cmd+Shift+O", Command::OpenFolder),
                    ];
                    let card = (width - 2.0 * GAP) / 3.0;
                    let (row, _) = ui.allocate_exact_size(Vec2::new(width, CARD), Sense::hover());
                    for (index, (icon, label, chord, action)) in actions.into_iter().enumerate() {
                        let left = row.left() + index as f32 * (card + GAP);
                        let rect = Rect::from_min_size(egui::pos2(left, row.top()), Vec2::new(card, CARD));
                        if action_card(ui, icons, rect, icon, &t(label), &(view.shortcut)(chord)) {
                            command = Some(action);
                        }
                    }
                    recent(ui, icons, "files", &t("Recent files"), view.recent_files, |index| {
                        command = Some(Command::OpenRecent(index));
                    });
                    recent(
                        ui,
                        icons,
                        "folder-open",
                        &t("Recent folders"),
                        view.recent_folders,
                        |index| {
                            command = Some(Command::OpenRecentWorkspace(index));
                        },
                    );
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

/// A large button: icon, label, and shortcut. The first one is the usual next step.
fn action_card(ui: &mut Ui, icons: &mut crisol::Icons, rect: Rect, icon: &str, label: &str, shortcut: &str) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(("welcome_card", icon)), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let visuals = ui.visuals().clone();
    let active = response.hovered() || response.has_focus();
    let (fill, border) = if active {
        (visuals.selection.bg_fill.gamma_multiply(0.45), visuals.hyperlink_color)
    } else {
        (visuals.window_fill, visuals.window_stroke.color)
    };
    ui.painter().rect(
        rect,
        8.0,
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let left = rect.left() + 14.0;
    icons.paint(
        ui,
        icon,
        egui::pos2(left + 10.0, rect.top() + 24.0),
        20.0,
        visuals.hyperlink_color,
    );
    let room = rect.width() - 28.0;
    crate::controls::paint_elided(
        ui,
        egui::pos2(left, rect.bottom() - 34.0),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        visuals.text_color(),
        room,
    );
    crate::controls::paint_elided(
        ui,
        egui::pos2(left, rect.bottom() - 16.0),
        Align2::LEFT_CENTER,
        shortcut,
        FontId::proportional(12.0),
        visuals.weak_text_color(),
        room,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn recent(
    ui: &mut Ui,
    icons: &mut crisol::Icons,
    icon: &str,
    title: &str,
    paths: &[String],
    mut open: impl FnMut(usize),
) {
    if paths.is_empty() {
        return;
    }
    ui.add_space(22.0);
    ui.label(egui::RichText::new(title).size(13.0).strong());
    ui.add_space(4.0);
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
        if row(ui, icons, icon, &name, &parent, &path.display().to_string()) {
            open(index);
        }
    }
}

/// A clickable row: the label, and a weak detail at the right that gives way to it.
fn row(ui: &mut Ui, icons: &mut crisol::Icons, icon: &str, label: &str, detail: &str, tooltip: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let visuals = ui.visuals();
    if response.hovered() || response.has_focus() {
        ui.painter()
            .rect_filled(rect, 5.0, visuals.widgets.hovered.weak_bg_fill);
    }
    let center = egui::pos2(rect.left() + 16.0, rect.center().y);
    icons.paint(ui, icon, center, 15.0, visuals.weak_text_color());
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
        egui::pos2(rect.left() + 32.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        visuals.text_color(),
        rect.width() - 42.0,
    );
    let room = rect.width() - 42.0 - used - 16.0;
    if !detail.is_empty() && room > 40.0 {
        // Keep the end of a path: its last folders tell two files apart.
        let fits = (room / 6.2) as usize;
        crate::controls::paint_elided(
            ui,
            egui::pos2(rect.right() - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            &crisol::ellipsize_start(detail, fits),
            FontId::proportional(12.0),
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
        let mut icons = crisol::Icons::new();
        let mut harness = Harness::builder()
            .with_size(egui::vec2(640.0, 620.0))
            .with_context_setup(|ctx| mdview_theme::apply_id(ctx, mdview_theme::ThemeId::GithubLight))
            .build_ui(move |ui| {
                let view = WelcomeView {
                    translations: &translations,
                    lang,
                    recent_files: &files,
                    recent_folders: &folders,
                    shortcut: &|chord| chord.to_owned(),
                };
                if let Some(command) = show_welcome(ui, &mut icons, &view) {
                    sink.borrow_mut().push(command);
                }
            });
        harness.run();
        harness.snapshot("welcome");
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
