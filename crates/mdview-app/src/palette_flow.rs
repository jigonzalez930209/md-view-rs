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
            self.quick_open_items()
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
                ("Export as PDF…", Command::ExportPdf),
                ("Print…", Command::Print),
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
                ("Line numbers", Command::ToggleLineNumbers),
                ("Synchronize scrolling", Command::ToggleSyncScroll),
                ("Workspace sidebar", Command::ToggleSidebar),
                ("Document outline", Command::ToggleOutline),
                ("Close Tab", Command::CloseTab),
                ("Reopen Closed Tab", Command::ReopenClosedTab),
                ("Quick Open…", Command::QuickOpen),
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
            let themes = mdview_theme::ThemeId::ALL.into_iter().map(|id| {
                let kind = if id.mode() == mdview_theme::ThemeMode::Dark {
                    "Dark theme"
                } else {
                    "Light theme"
                };
                crisol::PaletteItem {
                    label: format!("{}: {}", self.t(kind), id.label()),
                    detail: String::new(),
                    value: Command::SetThemeId(id),
                }
            });
            entries
                .into_iter()
                .map(|(label, command)| crisol::PaletteItem {
                    label: self.t(label),
                    detail: crate::commands::shortcut_label(&command).unwrap_or_default(),
                    value: command,
                })
                .chain(themes)
                .collect()
        };
        let title = if self.palette_files {
            self.t("Quick Open")
        } else {
            self.t("Command Palette")
        };
        let hint = self.t(if self.palette_files {
            "Type a file name"
        } else {
            "Type a command"
        });
        let empty = self.t("No matches");
        let close = self.t("Close");
        let labels = crisol::PaletteLabels {
            title: &title,
            hint: &hint,
            empty: &empty,
            close: &close,
        };
        if let Some(command) = crate::palette_view::show_palette(ctx, &mut self.palette, labels, &items) {
            self.handle_command(ctx, command);
        }
    }

    /// Open tabs, then recent files, then the workspace, each file once.
    fn quick_open_items(&self) -> Vec<crisol::PaletteItem<Command>> {
        let root = self.workspace.as_ref().map(mdview_workspace::Workspace::root);
        let item = |path: &std::path::Path, label: String, value: Command| crisol::PaletteItem {
            label,
            // Inside the workspace the folder from its root is enough to tell files apart.
            detail: root
                .and_then(|root| path.strip_prefix(root).ok())
                .unwrap_or(path)
                .display()
                .to_string(),
            value,
        };
        let name = |path: &std::path::Path| {
            path.file_name().map_or_else(
                || path.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            )
        };
        let untitled = self.t("Untitled");
        let mut seen = std::collections::HashSet::new();
        let mut items = Vec::new();
        for (index, tab) in self.tabs.tabs().iter().enumerate() {
            let value = Command::ActivateTab(index);
            if let Some(path) = tab.editor.document().path() {
                seen.insert(path);
                items.push(item(path, tab.label(&untitled), value));
            } else if !tab.shows_welcome() {
                items.push(crisol::PaletteItem {
                    label: tab.label(&untitled),
                    detail: String::new(),
                    value,
                });
            }
        }
        for (index, path) in self.prefs.get().session.recent_files.iter().enumerate() {
            let path = std::path::Path::new(path);
            if seen.insert(path) {
                items.push(item(path, name(path), Command::OpenRecent(index)));
            }
        }
        for path in &self.quick_open_paths {
            if seen.insert(path) {
                items.push(item(path, name(path), Command::OpenPath(path.clone())));
            }
        }
        items
    }
}
