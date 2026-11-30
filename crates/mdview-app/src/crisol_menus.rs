//! Crisol title-bar menus.
//!
//! The menu tree mirrors the application command set and renders with Crisol's menu
//! primitives, so the title bar, keyboard menu, and command palette share one visual
//! language.

use crisol::egui;
use mdview_ui::Command;

/// Draw the File/Edit/View/Go/Help menus and store the selected command.
pub(crate) fn show_menus(
    ui: &mut egui::Ui,
    icons: &mut crisol::Icons,
    state: &mdview_ui::TitleBarState<'_>,
    command: &mut Option<Command>,
) {
    let t = |source: &str| state.translations.t(state.lang, source);
    let file = t("File");
    let edit = t("Edit");
    let view = t("View");
    let go = t("Go");
    let help = t("Help");

    crisol::title_menu(ui, &file, 200.0, |ui| {
        ui.set_width(200.0);
        item(
            ui,
            icons,
            command,
            "plus",
            &t("New"),
            Some("Ctrl+N"),
            true,
            Command::New,
        );
        item(
            ui,
            icons,
            command,
            "file-plus",
            &t("New File in Workspace"),
            None,
            state.workspace_open,
            Command::NewFile,
        );
        item(
            ui,
            icons,
            command,
            "folder-open",
            &t("Open…"),
            Some("Ctrl+O"),
            true,
            Command::Open,
        );
        item(
            ui,
            icons,
            command,
            "folder-open",
            &t("Open Folder…"),
            Some("Ctrl+Shift+O"),
            true,
            Command::OpenFolder,
        );
        ui.separator();
        item(
            ui,
            icons,
            command,
            "save",
            &t("Save"),
            Some("Ctrl+S"),
            true,
            Command::Save,
        );
        item(
            ui,
            icons,
            command,
            "save",
            &t("Save As…"),
            Some("Ctrl+Shift+S"),
            true,
            Command::SaveAs,
        );
        ui.menu_button(t("Reopen with Encoding"), |ui| {
            crisol::compact_menu(ui);
            ui.set_width(200.0);
            for encoding in [
                mdview_model::Encoding::Utf8,
                mdview_model::Encoding::Utf16Le,
                mdview_model::Encoding::Utf16Be,
                mdview_model::Encoding::Windows1252,
                mdview_model::Encoding::Iso8859_1,
                mdview_model::Encoding::ShiftJis,
            ] {
                if crate::crisol_menu::menu_item(ui, icons, "refresh", encoding.label(), None, false) {
                    *command = Some(Command::ReloadEncoding(encoding));
                    ui.close();
                }
            }
        });
        ui.separator();
        item(
            ui,
            icons,
            command,
            "edit",
            &t("Rename File…"),
            Some("F2"),
            true,
            Command::RenameFile,
        );
        item(
            ui,
            icons,
            command,
            "close",
            &t("Delete File…"),
            None,
            true,
            Command::DeleteFile,
        );
        ui.separator();
        item(
            ui,
            icons,
            command,
            "close",
            &t("Close Tab"),
            Some("Ctrl+W"),
            true,
            Command::CloseTab,
        );
        item(
            ui,
            icons,
            command,
            "close",
            &t("Close Folder"),
            None,
            state.workspace_open,
            Command::CloseFolder,
        );
        ui.separator();
        item(
            ui,
            icons,
            command,
            "close",
            &t("Quit"),
            Some("Ctrl+Q"),
            true,
            Command::Quit,
        );
    });

    crisol::title_menu(ui, &edit, 200.0, |ui| {
        ui.set_width(200.0);
        item(
            ui,
            icons,
            command,
            "search",
            &t("Find"),
            Some("Ctrl+F"),
            true,
            Command::Find,
        );
        item(
            ui,
            icons,
            command,
            "files",
            &t("Search in Workspace…"),
            Some("Ctrl+Shift+F"),
            true,
            Command::SearchWorkspace,
        );
        item(
            ui,
            icons,
            command,
            "edit",
            &t("Replace"),
            Some("Ctrl+H"),
            true,
            Command::Replace,
        );
        item(
            ui,
            icons,
            command,
            "history",
            &t("Go to Line"),
            Some("Ctrl+G"),
            true,
            Command::GotoLine,
        );
        ui.separator();
        item(
            ui,
            icons,
            command,
            "fmt-equation-edit",
            &t("Insert LaTeX Block"),
            Some("Ctrl+Shift+M"),
            true,
            Command::InsertLatexBlock,
        );
        item(
            ui,
            icons,
            command,
            "fmt-equation",
            &t("Equation Editor…"),
            Some("Alt+="),
            true,
            Command::EquationEditor,
        );
        ui.separator();
        item(
            ui,
            icons,
            command,
            "command",
            &t("Command Palette…"),
            Some("Ctrl+Shift+P"),
            true,
            Command::CommandPalette,
        );
    });

    crisol::title_menu(ui, &view, 200.0, |ui| {
        ui.set_width(200.0);
        if crisol::menu_toggle(
            ui,
            &t("Edit mode"),
            state.mode == mdview_ui::ViewMode::Edit,
            state.can_edit,
        ) {
            *command = Some(Command::SetMode(mdview_ui::ViewMode::Edit));
        }
        if crisol::menu_toggle(
            ui,
            &t("Reading view"),
            state.mode == mdview_ui::ViewMode::View,
            state.can_view,
        ) {
            *command = Some(Command::SetMode(mdview_ui::ViewMode::View));
        }
        if crisol::menu_toggle(
            ui,
            &t("Split view"),
            state.mode == mdview_ui::ViewMode::Split,
            state.can_split,
        ) {
            *command = Some(Command::SetMode(mdview_ui::ViewMode::Split));
        }
        ui.separator();
        if crisol::menu_toggle(
            ui,
            &t("Synchronize scrolling"),
            state.sync_scroll,
            state.mode == mdview_ui::ViewMode::Split,
        ) {
            *command = Some(Command::ToggleSyncScroll);
        }
        if crisol::menu_toggle(ui, &t("Word wrap"), state.wrap, true) {
            *command = Some(Command::ToggleWrap);
        }
        if crisol::menu_toggle(ui, &t("Line numbers"), state.line_numbers, true) {
            *command = Some(Command::ToggleLineNumbers);
        }
        if crisol::menu_toggle(ui, &t("Workspace sidebar"), state.sidebar_open, state.workspace_open) {
            *command = Some(Command::ToggleSidebar);
        }
        ui.separator();
        item(
            ui,
            icons,
            command,
            "command",
            &t("Command Palette…"),
            Some("Ctrl+Shift+P"),
            true,
            Command::CommandPalette,
        );
        item(
            ui,
            icons,
            command,
            "files",
            &t("Quick Open…"),
            Some("Ctrl+P"),
            true,
            Command::QuickOpen,
        );
    });

    crisol::title_menu(ui, &go, 200.0, |ui| {
        ui.set_width(200.0);
        item(
            ui,
            icons,
            command,
            "back",
            &t("Back"),
            Some("Alt+Left"),
            state.can_back,
            Command::Back,
        );
        item(
            ui,
            icons,
            command,
            "forward",
            &t("Forward"),
            Some("Alt+Right"),
            state.can_forward,
            Command::Forward,
        );
        ui.separator();
        item(
            ui,
            icons,
            command,
            "files",
            &t("Quick Open…"),
            Some("Ctrl+P"),
            true,
            Command::QuickOpen,
        );
        item(
            ui,
            icons,
            command,
            "forward",
            &t("Next Tab"),
            Some("Ctrl+Tab"),
            true,
            Command::NextTab,
        );
        item(
            ui,
            icons,
            command,
            "back",
            &t("Previous Tab"),
            Some("Ctrl+Shift+Tab"),
            true,
            Command::PreviousTab,
        );
    });

    crisol::title_menu(ui, &help, 200.0, |ui| {
        ui.set_width(200.0);
        item(
            ui,
            icons,
            command,
            "settings",
            &t("Settings…"),
            Some("Ctrl+,"),
            true,
            Command::Settings,
        );
        item(
            ui,
            icons,
            command,
            "refresh",
            &t("Check for Updates…"),
            None,
            true,
            Command::CheckUpdates,
        );
        item(
            ui,
            icons,
            command,
            "files",
            &t("Open Logs"),
            None,
            true,
            Command::OpenLogs,
        );
        ui.separator();
        item(
            ui,
            icons,
            command,
            "logo",
            &t("About MD View"),
            None,
            true,
            Command::About,
        );
    });
}

#[allow(clippy::too_many_arguments)]
fn item(
    ui: &mut egui::Ui,
    icons: &mut crisol::Icons,
    command: &mut Option<Command>,
    icon: &str,
    label: &str,
    shortcut: Option<&str>,
    enabled: bool,
    action: Command,
) {
    if enabled && crate::crisol_menu::menu_item(ui, icons, icon, label, shortcut, false) {
        *command = Some(action);
        ui.close();
    }
}
