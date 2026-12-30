//! Crisol title-bar menus.
//!
//! The menu tree mirrors the application command set and renders with Crisol's menu
//! primitives, so the title bar, keyboard menu, and command palette share one visual
//! language.

use crisol::egui;
use mdview_ui::Command;

use crate::crisol_menu_rows::{RecentEntries, check, item, recent_menu, submenu, theme_menu};

/// View preferences shown in the View menu.
pub(crate) struct ViewOptions {
    pub(crate) theme: mdview_theme::ThemeId,
    pub(crate) follow_system: bool,
    pub(crate) outline: bool,
}

/// Draw the File/Edit/View/Go/Help menus and store the selected command.
pub(crate) fn show_menus(
    ui: &mut egui::Ui,
    icons: &mut crisol::Icons,
    state: &mdview_ui::TitleBarState<'_>,
    recent: &RecentEntries<'_>,
    options: &ViewOptions,
    command: &mut Option<Command>,
) {
    let t = |source: &str| state.translations.t(state.lang, source);
    let file = t("File");
    let edit = t("Edit");
    let view = t("View");
    let go = t("Go");
    let help = t("Help");

    crisol::title_menu(ui, &file, 200.0, |ui| {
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
        submenu(ui, icons, &t("Open Recent"), |ui, icons| {
            recent_menu(ui, icons, recent, command, &t)
        });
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
        item(
            ui,
            icons,
            command,
            "file-plus",
            &t("Export as PDF…"),
            None,
            state.can_view,
            Command::ExportPdf,
        );
        item(
            ui,
            icons,
            command,
            "files",
            &t("Print…"),
            None,
            state.can_view,
            Command::Print,
        );
        submenu(ui, icons, &t("Reopen with Encoding"), |ui, icons| {
            for encoding in [
                mdview_model::Encoding::Utf8,
                mdview_model::Encoding::Utf16Le,
                mdview_model::Encoding::Utf16Be,
                mdview_model::Encoding::Windows1252,
                mdview_model::Encoding::Iso8859_1,
                mdview_model::Encoding::ShiftJis,
            ] {
                item(
                    ui,
                    icons,
                    command,
                    "refresh",
                    encoding.label(),
                    None,
                    true,
                    Command::ReloadEncoding(encoding),
                );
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
            state.has_file,
            Command::RenameFile,
        );
        item(
            ui,
            icons,
            command,
            "close",
            &t("Delete File…"),
            None,
            state.has_file,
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
            "history",
            &t("Reopen Closed Tab"),
            Some("Ctrl+Shift+T"),
            state.can_reopen,
            Command::ReopenClosedTab,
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
        check(
            ui,
            command,
            &t("Edit mode"),
            (state.mode != mdview_ui::ViewMode::Edit).then_some("Ctrl+E"),
            state.mode == mdview_ui::ViewMode::Edit,
            state.can_edit,
            Command::SetMode(mdview_ui::ViewMode::Edit),
        );
        check(
            ui,
            command,
            &t("Reading view"),
            (state.mode == mdview_ui::ViewMode::Edit).then_some("Ctrl+E"),
            state.mode == mdview_ui::ViewMode::View,
            state.can_view,
            Command::SetMode(mdview_ui::ViewMode::View),
        );
        check(
            ui,
            command,
            &t("Split view"),
            Some("Ctrl+Shift+E"),
            state.mode == mdview_ui::ViewMode::Split,
            state.can_split,
            Command::SetMode(mdview_ui::ViewMode::Split),
        );
        ui.separator();
        check(
            ui,
            command,
            &t("Synchronize scrolling"),
            None,
            state.sync_scroll,
            state.mode == mdview_ui::ViewMode::Split,
            Command::ToggleSyncScroll,
        );
        check(
            ui,
            command,
            &t("Word wrap"),
            None,
            state.wrap,
            true,
            Command::ToggleWrap,
        );
        check(
            ui,
            command,
            &t("Line numbers"),
            None,
            state.line_numbers,
            true,
            Command::ToggleLineNumbers,
        );
        check(
            ui,
            command,
            &t("Workspace sidebar"),
            Some("Ctrl+B"),
            state.sidebar_open,
            state.workspace_open,
            Command::ToggleSidebar,
        );
        check(
            ui,
            command,
            &t("Document outline"),
            None,
            options.outline,
            true,
            Command::ToggleOutline,
        );
        ui.separator();
        submenu(ui, icons, &t("Theme"), |ui, _| theme_menu(ui, options, command, &t));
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
