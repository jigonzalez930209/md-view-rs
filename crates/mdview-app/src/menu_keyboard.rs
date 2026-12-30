//! Keyboard menu groups and display.

use crisol::egui;
use mdview_ui::Command;

use crate::app::MdViewApp;

impl MdViewApp {
    pub(crate) fn keyboard_menu_groups(&self) -> Vec<crisol::MenuGroup<Command>> {
        let t = |source: &str| self.t(source);
        let entry = |label: &str, command: Command| crisol::MenuEntry {
            label: t(label),
            value: command,
        };
        vec![
            crisol::MenuGroup {
                label: t("File"),
                entries: vec![
                    entry("New", Command::New),
                    entry("New File in Workspace", Command::NewFile),
                    entry("Open…", Command::Open),
                    entry("Open Folder…", Command::OpenFolder),
                    entry("Save", Command::Save),
                    entry("Save As…", Command::SaveAs),
                    entry("Export as PDF…", Command::ExportPdf),
                    entry("Print…", Command::Print),
                    entry("Rename File…", Command::RenameFile),
                    entry("Delete File…", Command::DeleteFile),
                    entry("Close Tab", Command::CloseTab),
                    entry("Close Folder", Command::CloseFolder),
                    entry("Quit", Command::Quit),
                ],
            },
            crisol::MenuGroup {
                label: t("Edit"),
                entries: vec![
                    entry("Find", Command::Find),
                    entry("Replace", Command::Replace),
                    entry("Search in Workspace…", Command::SearchWorkspace),
                    entry("Go to Line", Command::GotoLine),
                    entry("Insert LaTeX Block", Command::InsertLatexBlock),
                    entry("Equation Editor…", Command::EquationEditor),
                    entry("Command Palette…", Command::CommandPalette),
                ],
            },
            crisol::MenuGroup {
                label: t("View"),
                entries: vec![
                    entry("Edit mode", Command::SetMode(mdview_ui::ViewMode::Edit)),
                    entry("Reading view", Command::SetMode(mdview_ui::ViewMode::View)),
                    entry("Split view", Command::SetMode(mdview_ui::ViewMode::Split)),
                    entry("Synchronize scrolling", Command::ToggleSyncScroll),
                    entry("Word wrap", Command::ToggleWrap),
                    entry("Line numbers", Command::ToggleLineNumbers),
                    entry("Command Palette…", Command::CommandPalette),
                    entry("Quick Open…", Command::QuickOpen),
                ],
            },
            crisol::MenuGroup {
                label: t("Go"),
                entries: vec![
                    entry("Back", Command::Back),
                    entry("Forward", Command::Forward),
                    entry("Quick Open…", Command::QuickOpen),
                    entry("Next Tab", Command::NextTab),
                    entry("Previous Tab", Command::PreviousTab),
                ],
            },
            crisol::MenuGroup {
                label: t("Help"),
                entries: vec![
                    entry("Settings…", Command::Settings),
                    entry("Check for Updates…", Command::CheckUpdates),
                    entry("About MD View", Command::About),
                    entry("Open Logs", Command::OpenLogs),
                ],
            },
        ]
    }

    pub(crate) fn show_keyboard_menu(&mut self, ctx: &egui::Context) {
        let groups = self.keyboard_menu_groups();
        let hint = self.t("F10 or Alt+letter opens a menu. Arrows move, Enter runs, Esc closes.");
        if let Some(command) = crisol::show_keyboard_menu(ctx, &mut self.keyboard_menu, &groups, &hint) {
            self.handle_command(ctx, command);
        }
    }
}
