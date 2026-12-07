//! Command palette and quick-open flow.

use crisol::egui;
use mdview_ui::Command;

use crate::app::MdViewApp;

impl MdViewApp {
    pub(crate) fn show_palette_flow(&mut self, ctx: &egui::Context) {
        if !self.palette.open {
            return;
        }
        let items = if self.palette_files {
            let mut items = self
                .tabs
                .tabs()
                .iter()
                .enumerate()
                .map(|(index, tab)| crisol::PaletteItem {
                    label: tab.label(),
                    detail: tab
                        .editor
                        .document()
                        .path()
                        .map(|path| path.to_string_lossy().into_owned())
                        .unwrap_or_else(|| self.t("Untitled")),
                    value: Command::ActivateTab(index),
                })
                .collect::<Vec<_>>();
            for (index, path) in self.prefs.get().session.recent_files.iter().enumerate() {
                items.push(crisol::PaletteItem {
                    label: std::path::Path::new(path)
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.clone()),
                    detail: path.clone(),
                    value: Command::OpenRecent(index),
                });
            }
            for path in &self.quick_open_paths {
                if self.tabs.find_path(path).is_some() {
                    continue;
                }
                items.push(crisol::PaletteItem {
                    label: path
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    detail: path.to_string_lossy().into_owned(),
                    value: Command::OpenPath(path.clone()),
                });
            }
            items
        } else {
            use mdview_editor::MarkdownAction;
            let format = Command::Format;
            let entries: Vec<(&str, Command)> = vec![
                ("New", Command::New),
                ("New File in Workspace", Command::NewFile),
                ("Open…", Command::Open),
                ("Open Folder…", Command::OpenFolder),
                ("Save", Command::Save),
                ("Save As…", Command::SaveAs),
                ("Settings…", Command::Settings),
                ("Rename File…", Command::RenameFile),
                ("Delete File…", Command::DeleteFile),
                ("Find", Command::Find),
                ("Replace", Command::Replace),
                ("Go to Line", Command::GotoLine),
                ("Insert LaTeX Block", Command::InsertLatexBlock),
                ("Equation Editor…", Command::EquationEditor),
                ("Format: Bold", format(MarkdownAction::Bold)),
                ("Format: Italic", format(MarkdownAction::Italic)),
                ("Format: Underline", format(MarkdownAction::Underline)),
                ("Format: Heading 1", format(MarkdownAction::Heading(1))),
                ("Format: Heading 2", format(MarkdownAction::Heading(2))),
                ("Format: Heading 3", format(MarkdownAction::Heading(3))),
                ("Format: Normal text", format(MarkdownAction::Heading(0))),
                ("Format: Quote", format(MarkdownAction::Quote)),
                ("Format: Code", format(MarkdownAction::Code)),
                ("Format: Link", format(MarkdownAction::Link)),
                ("Format: Bulleted list", format(MarkdownAction::BulletList)),
                ("Format: Numbered list", format(MarkdownAction::NumberedList)),
                ("Format: Task list", format(MarkdownAction::TaskList)),
                (
                    "Format: Table 3 × 3",
                    format(MarkdownAction::Table { rows: 3, columns: 3 }),
                ),
                ("Edit mode", Command::SetMode(mdview_ui::ViewMode::Edit)),
                ("Reading view", Command::SetMode(mdview_ui::ViewMode::View)),
                ("Split view", Command::SetMode(mdview_ui::ViewMode::Split)),
                ("Word wrap", Command::ToggleWrap),
                ("Workspace sidebar", Command::ToggleSidebar),
                ("About MD View", Command::About),
                ("Quit", Command::Quit),
                ("Back", Command::Back),
                ("Forward", Command::Forward),
                ("Search", Command::Search),
                ("Search in Workspace…", Command::SearchWorkspace),
                ("Close Other Tabs", Command::CloseOtherTabs),
                ("Close Saved Tabs", Command::CloseSavedTabs),
                ("Open Containing Folder", Command::RevealActive),
                ("Next Tab", Command::NextTab),
                ("Previous Tab", Command::PreviousTab),
                ("Check for Updates…", Command::CheckUpdates),
                ("Pause SVG animations", Command::ToggleAnimations),
                ("Reduce motion", Command::ToggleReduceMotion),
                ("Open Logs", Command::OpenLogs),
                (
                    "Language: Follow system",
                    Command::SetLanguage(mdview_i18n::LanguagePreference::Auto),
                ),
                (
                    "Language: English",
                    Command::SetLanguage(mdview_i18n::LanguagePreference::English),
                ),
                (
                    "Language: Spanish",
                    Command::SetLanguage(mdview_i18n::LanguagePreference::Spanish),
                ),
                (
                    "Language: Pseudo-locale",
                    Command::SetLanguage(mdview_i18n::LanguagePreference::Pseudo),
                ),
            ];
            entries
                .into_iter()
                .map(|(label, command)| crisol::PaletteItem {
                    label: self.t(label),
                    detail: String::new(),
                    value: command,
                })
                .collect()
        };
        let title = if self.palette_files {
            self.t("Quick Open")
        } else {
            self.t("Command Palette")
        };
        let hint = self.t("Type a command or file name");
        let empty = self.t("No matches");
        let close = self.t("Close");
        let labels = crisol::PaletteLabels {
            title: &title,
            hint: &hint,
            empty: &empty,
            close: &close,
        };
        if let Some(command) = crisol::show_palette(ctx, &mut self.palette, labels, &items) {
            self.handle_command(ctx, command);
        }
    }
}
