//! Rows and submenus shared by the title-bar menus.

use crisol::egui;
use mdview_ui::Command;

#[allow(clippy::too_many_arguments)]
pub(crate) fn item(
    ui: &mut egui::Ui,
    icons: &mut crisol::Icons,
    command: &mut Option<Command>,
    icon: &str,
    label: &str,
    shortcut: Option<&str>,
    enabled: bool,
    action: Command,
) {
    if crate::crisol_menu::menu_item_enabled(ui, icons, icon, label, shortcut, false, enabled) {
        *command = Some(action);
        ui.close();
    }
}

pub(crate) fn check(
    ui: &mut egui::Ui,
    command: &mut Option<Command>,
    label: &str,
    shortcut: Option<&str>,
    on: bool,
    enabled: bool,
    action: Command,
) {
    if crate::crisol_menu::menu_check(ui, label, shortcut, on, enabled) {
        *command = Some(action);
        ui.close();
    }
}

/// A submenu button aligned with the icon rows around it.
pub(crate) fn submenu(
    ui: &mut egui::Ui,
    icons: &mut crisol::Icons,
    label: &str,
    add: impl FnOnce(&mut egui::Ui, &mut crisol::Icons),
) {
    let style = crisol::style::get(ui.ctx());
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(25.0, 2.0);
        ui.spacing_mut().interact_size.y = style.menu_row_height();
        let text = egui::RichText::new(label).font(style.font(12.0));
        let add = |ui: &mut egui::Ui| {
            crisol::compact_menu(ui);
            add(ui, icons);
        };
        ui.menu_button(text, add);
    });
}

/// Recent files and folders for the File menu, newest first.
pub(crate) struct RecentEntries<'a> {
    pub(crate) files: &'a [String],
    pub(crate) folders: &'a [String],
}

pub(crate) fn recent_menu(
    ui: &mut egui::Ui,
    icons: &mut crisol::Icons,
    recent: &RecentEntries<'_>,
    command: &mut Option<Command>,
    t: &dyn Fn(&str) -> String,
) {
    let name = |path: &str| {
        let path = std::path::Path::new(path);
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        // The parent folder tells two README.md apart.
        let parent = path.parent().and_then(std::path::Path::file_name);
        (name, parent.map(|parent| parent.to_string_lossy().into_owned()))
    };
    if recent.files.is_empty() && recent.folders.is_empty() {
        item(
            ui,
            icons,
            command,
            "history",
            &t("No recent files"),
            None,
            false,
            Command::ClearRecent,
        );
        return;
    }
    for (index, path) in recent.files.iter().take(10).enumerate() {
        let (name, parent) = name(path);
        item(
            ui,
            icons,
            command,
            "file",
            &name,
            parent.as_deref(),
            true,
            Command::OpenRecent(index),
        );
    }
    if !recent.files.is_empty() && !recent.folders.is_empty() {
        ui.separator();
    }
    for (index, path) in recent.folders.iter().take(5).enumerate() {
        let (name, parent) = name(path);
        item(
            ui,
            icons,
            command,
            "folder-open",
            &name,
            parent.as_deref(),
            true,
            Command::OpenRecentWorkspace(index),
        );
    }
    if !recent.files.is_empty() {
        ui.separator();
        item(
            ui,
            icons,
            command,
            "close",
            &t("Clear recent files"),
            None,
            true,
            Command::ClearRecent,
        );
    }
}

/// Every theme, light ones first, and the option to follow the desktop.
pub(crate) fn theme_menu(
    ui: &mut egui::Ui,
    options: &crate::crisol_menus::ViewOptions,
    command: &mut Option<Command>,
    t: &dyn Fn(&str) -> String,
) {
    check(
        ui,
        command,
        &t("Follow system"),
        None,
        options.follow_system,
        true,
        Command::SetFollowSystem(!options.follow_system),
    );
    for dark in [false, true] {
        ui.separator();
        for id in mdview_theme::ThemeId::ALL {
            if (id.mode() == mdview_theme::ThemeMode::Dark) == dark {
                check(
                    ui,
                    command,
                    id.label(),
                    None,
                    id == options.theme,
                    true,
                    Command::SetThemeId(id),
                );
            }
        }
    }
}
