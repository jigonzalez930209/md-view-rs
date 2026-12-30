//! Menu commands, shortcuts, and native dialog continuations.

use crisol::egui;
use std::path::PathBuf;

use mdview_ui::{Command, ViewMode};

mod dialogs;
mod shortcuts;

pub(crate) use shortcuts::shortcut_label;

use crate::app::MdViewApp;

impl MdViewApp {
    pub(crate) fn handle_command(&mut self, ctx: &egui::Context, command: Command) {
        log::info!("command {command:?}");
        match command {
            Command::New => self.new_document(ctx),
            Command::Open => self.ask_open(),
            Command::OpenFolder => self.ask_open_folder(),
            Command::CloseFolder => self.close_workspace(ctx),
            Command::RenameFile => {
                if let Some(path) = self
                    .tabs
                    .active()
                    .editor
                    .document()
                    .path()
                    .map(std::path::Path::to_path_buf)
                {
                    log::debug!(
                        "rename prompt title={} confirm={} cancel={}",
                        self.t("Rename"),
                        self.t("Rename"),
                        self.t("Cancel")
                    );
                    self.sidebar.begin_rename(path);
                    self.sidebar.reveal();
                    ctx.request_repaint();
                } else {
                    self.show_error(self.t("This document has no file to rename."));
                }
            }
            Command::DeleteFile => {
                if let Some(path) = self
                    .tabs
                    .active()
                    .editor
                    .document()
                    .path()
                    .map(std::path::Path::to_path_buf)
                {
                    if self.path_is_external(&path) {
                        self.show_error(self.t("External files can only be renamed."));
                        return;
                    }
                    log::debug!(
                        "delete prompt title={} confirm={} cancel={}",
                        self.t("Delete"),
                        self.t("Delete"),
                        self.t("Cancel")
                    );
                    self.sidebar.begin_delete(path);
                    self.sidebar.reveal();
                    ctx.request_repaint();
                } else {
                    self.show_error(self.t("This document has no file to delete."));
                }
            }
            Command::NewFile => {
                if let Some(workspace) = &self.workspace {
                    let parent = workspace.root().to_path_buf();
                    self.sidebar.begin_new_file(parent);
                    self.sidebar.reveal();
                    ctx.request_repaint();
                }
            }
            Command::OpenRecentWorkspace(index) => {
                let recent = self.prefs.get().session.recent_workspaces.clone();
                if let Some(path) = recent.get(index) {
                    let path = PathBuf::from(path);
                    if path.is_dir() {
                        self.open_workspace(&path, ctx);
                    } else {
                        self.show_error(self.t("The recent workspace no longer exists."));
                    }
                }
            }
            Command::OpenPath(path) => {
                if let Err(error) = self.open_path(&path) {
                    self.show_error(format!("{} {error}", self.t("Could not open file.")));
                } else {
                    self.update_title(ctx);
                }
            }
            Command::OpenRecent(index) => {
                let recent = self.prefs.get().session.recent_files.clone();
                if let Some(path) = recent.get(index) {
                    let path = PathBuf::from(path);
                    if path.is_file() {
                        if let Err(error) = self.open_path(&path) {
                            self.show_error(format!("{} {error}", self.t("Could not open file.")));
                        } else {
                            self.update_title(ctx);
                        }
                    } else {
                        self.show_error(self.t("The recent file no longer exists."));
                    }
                }
            }
            Command::ClearRecent => {
                self.prefs.update(|prefs| prefs.session.recent_files.clear());
            }
            Command::Save => self.request_save(false),
            Command::SaveAs => {
                if !self.tabs.active().is_viewer() {
                    self.ask_save_as(crate::app::DialogThen::SaveAs);
                }
            }
            Command::ExportPdf => {
                if self.tabs.active().is_markdown() {
                    self.ask_export_pdf();
                }
            }
            Command::Print => {
                if self.tabs.active().is_markdown() {
                    self.print_active_markdown();
                }
            }
            Command::ReopenClosedTab => self.reopen_closed_tab(ctx),
            Command::CloseTab => self.close_tab(self.tabs.active_index(), ctx),
            Command::RevealActive => {
                if let Some(path) = self.active_document_path()
                    && let Err(error) = crate::workspace_ops::reveal(&path)
                {
                    self.show_error(format!("{} {error}", self.t("Could not open the folder.")));
                }
            }
            Command::CloseOtherTabs => {
                let active = self.tabs.active_index();
                let close = self
                    .tabs
                    .tabs()
                    .iter()
                    .enumerate()
                    .filter(|(index, tab)| *index != active && !tab.editor.document().is_dirty())
                    .map(|(index, _)| index)
                    .collect::<Vec<_>>();
                for index in close.into_iter().rev() {
                    self.remove_tab(index);
                }
                self.sync_session();
                self.update_title(ctx);
            }
            Command::CloseSavedTabs => {
                let close = self
                    .tabs
                    .tabs()
                    .iter()
                    .enumerate()
                    .filter(|(_, tab)| !tab.editor.document().is_dirty())
                    .map(|(index, _)| index)
                    .collect::<Vec<_>>();
                for index in close.into_iter().rev() {
                    self.remove_tab(index);
                }
                self.sync_session();
                self.update_title(ctx);
            }
            Command::MoveTabLeft => {
                let index = self.tabs.active_index();
                if index > 0 {
                    self.tabs.move_tab(index, index - 1);
                    self.sync_session();
                }
            }
            Command::MoveTabRight => {
                let index = self.tabs.active_index();
                if index + 1 < self.tabs.len() {
                    self.tabs.move_tab(index, index + 1);
                    self.sync_session();
                }
            }
            Command::NextTab => {
                let len = self.tabs.len();
                if len > 0 {
                    let next = (self.tabs.active_index() + 1) % len;
                    self.tabs.set_active(next);
                    self.update_title(ctx);
                }
            }
            Command::PreviousTab => {
                let len = self.tabs.len();
                if len > 0 {
                    let next = (self.tabs.active_index() + len - 1) % len;
                    self.tabs.set_active(next);
                    self.update_title(ctx);
                }
            }
            Command::ToggleSidebar => {
                self.sidebar.open = !self.sidebar.open;
                self.sync_session();
            }
            Command::ToggleOutline => {
                self.prefs
                    .update(|prefs| prefs.session.outline_open = !prefs.session.outline_open);
            }
            Command::Quit | Command::CloseWindow => {
                log::info!("window close requested");
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Command::MinimizeWindow => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
            Command::ToggleMaximizeWindow => {
                let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
            }
            Command::About => self.about_open = true,
            Command::Back => self.navigate_history(true, ctx),
            Command::Forward => self.navigate_history(false, ctx),
            Command::Search => {
                if self.search.open && self.search.scope == mdview_ui::SearchScope::Document {
                    self.search.close();
                } else {
                    self.search.open(mdview_ui::SearchScope::Document);
                }
            }
            Command::SearchWorkspace => self.search.open(mdview_ui::SearchScope::Workspace),
            // Reading stays reading: search the rendered document instead of opening the editor.
            Command::Find if self.tabs.active().mode == ViewMode::View && self.tabs.active().is_markdown() => {
                self.search.open(mdview_ui::SearchScope::Document);
            }
            Command::Find | Command::Replace | Command::GotoLine
                if self.tabs.active().is_viewer() || self.tabs.active().shows_welcome() => {}
            Command::Find => {
                self.ensure_edit_mode(ctx);
                self.tabs.editor_mut().open_find(false);
            }
            Command::Replace => {
                self.ensure_edit_mode(ctx);
                self.tabs.editor_mut().open_find(true);
            }
            Command::GotoLine => {
                self.ensure_edit_mode(ctx);
                self.tabs.editor_mut().open_goto();
            }
            Command::Format(action) => {
                if self.tabs.active().is_viewer() || !self.tabs.editor().is_markdown() {
                    return;
                }
                self.ensure_edit_mode(ctx);
                self.tabs.editor_mut().apply_markdown(action);
            }
            Command::InsertLatexBlock => {
                if self.tabs.active().is_viewer() {
                    return;
                }
                self.ensure_edit_mode(ctx);
                let editor = self.tabs.editor_mut();
                editor.insert_latex_block();
                editor.request_focus();
            }
            Command::EquationEditor => {
                if self.tabs.active().is_viewer() || !self.tabs.editor().is_markdown() {
                    return;
                }
                self.ensure_edit_mode(ctx);
                let editor = self.tabs.editor_mut();
                let identity = editor.identity();
                let action = mdview_ui::FormatBarAction::EditEquation(None);
                if let Some(open) = crate::math_flow::equation_action(editor, action) {
                    self.open_math_editor(identity, open);
                }
            }
            Command::ToggleWrap => {
                let wrap = !self.tabs.editor().status().wrap;
                let mut wrapping = self.prefs.get().editor.wrapping();
                if self.tabs.active().is_markdown() {
                    wrapping.markdown = wrap;
                } else {
                    wrapping.code = wrap;
                }
                self.set_wrap(wrapping);
            }
            Command::SetWrap(wrap) => self.set_wrap(wrap),
            Command::ToggleLineNumbers => {
                let line_numbers = !self.tabs.editor().status().line_numbers;
                self.prefs.update(|prefs| prefs.editor.line_numbers = line_numbers);
                self.apply_editor_view();
                self.sync_session();
            }
            Command::ReloadEncoding(encoding) => self.reload_encoding(ctx, encoding),
            Command::SetThemeId(id) => {
                self.theme_id = id;
                self.prefs.update(|prefs| prefs.set_theme_id(id));
                self.resolve_theme(ctx);
            }
            Command::SetZoom(zoom) => {
                // Snap to the 10% steps so repeated +/- never drifts to 1.0999999.
                let zoom = ((zoom * 10.0).round() / 10.0).clamp(0.8, 2.0);
                self.prefs.update(|prefs| prefs.appearance.zoom = zoom);
                ctx.set_zoom_factor(zoom);
            }
            Command::ActivateTab(index) => {
                self.tabs.set_active(index);
                self.update_title(ctx);
            }
            Command::Settings => {
                self.palette.open = false;
                self.settings_open = true;
            }
            Command::CommandPalette => {
                self.settings_open = false;
                self.palette.open();
                self.palette_files = false;
            }
            Command::CheckUpdates => self.check_for_updates(),
            Command::ToggleAutoUpdates => {
                let auto = !self.prefs.get().updates.auto;
                self.prefs.update(|prefs| prefs.updates.auto = auto);
                if !auto {
                    // Turning it off stops a launch check or download that is still running.
                    self.auto_update = None;
                }
            }
            Command::OpenLogs => {
                let directory = crate::logging::log_directory();
                if let Err(error) = open::that(&directory) {
                    self.show_error(format!("{} {error}", self.t("Could not open the folder.")));
                }
            }
            Command::QuickOpen => {
                if let Some(workspace) = &self.workspace {
                    self.quick_open_paths = workspace.file_index(5000);
                }
                self.settings_open = false;
                self.palette.open();
                self.palette_files = true;
            }
            Command::SetFollowSystem(follow) => {
                self.follow_system = follow;
                self.prefs.update(|prefs| prefs.appearance.follow_system = follow);
                self.resolve_theme(ctx);
            }
            Command::SetLanguage(preference) => {
                self.language = preference;
                self.translations = if preference == mdview_i18n::LanguagePreference::Pseudo {
                    mdview_i18n::Translations::with_pseudo()
                } else {
                    mdview_i18n::Translations::new()
                };
                self.lang = self.translations.lang(preference);
                mdview_editor::set_widget_labels(ctx, |source| self.t(source));
                self.prefs.update(|prefs| prefs.set_language_preference(preference));
            }
            Command::ToggleRemoteMedia => {
                let remote = !self.prefs.get().media.remote_images;
                self.prefs.update(|prefs| prefs.media.remote_images = remote);
            }
            Command::TogglePrivateNetworks => {
                let private = !self.prefs.get().media.private_networks;
                self.prefs.update(|prefs| prefs.media.private_networks = private);
            }
            Command::ToggleAnimations => {
                let animate = !self.prefs.get().media.animate_svg;
                self.prefs.update(|prefs| prefs.media.animate_svg = animate);
                self.media.set_playing(animate);
            }
            Command::ToggleReduceMotion => {
                let reduce = !self.prefs.get().media.reduce_motion;
                self.prefs.update(|prefs| prefs.media.reduce_motion = reduce);
                self.media.set_reduced_motion(reduce);
            }
            Command::SetReadingMargins(margins) => {
                self.prefs
                    .update(|prefs| prefs.reading.margin_percent = margins.percent());
            }
            Command::SetEditorStyle(style) => {
                let style = style.sanitized();
                self.prefs.update(|prefs| prefs.editor.set_style(style));
                self.tabs.set_style(style);
            }
            Command::SetReadingTypography(typography) => {
                let typography = typography.sanitized();
                self.prefs.update(|prefs| {
                    prefs.reading.body_size = typography.body;
                    prefs.reading.heading_size = typography.headings;
                    prefs.reading.code_size = typography.code;
                    prefs.reading.table_size = typography.tables;
                    prefs.reading.math_size = typography.math;
                });
            }
            Command::ToggleShowHidden => {
                let show = !self.sidebar.show_hidden;
                self.sidebar.show_hidden = show;
                if let Some(workspace) = &mut self.workspace {
                    workspace.set_show_hidden(show);
                }
                self.prefs.update(|prefs| prefs.session.show_hidden = show);
                self.sync_session();
            }
            Command::ToggleRespectGitignore => {
                let respect = !self.sidebar.respect_gitignore;
                self.sidebar.respect_gitignore = respect;
                if let Some(workspace) = &mut self.workspace {
                    workspace.set_respect_gitignore(respect);
                }
                self.prefs.update(|prefs| prefs.session.respect_gitignore = respect);
                self.sync_session();
            }
            Command::ToggleSyncScroll => {
                let sync = !self.prefs.get().editor.sync_scroll;
                self.prefs.update(|prefs| prefs.editor.sync_scroll = sync);
                self.sync_session();
            }
            Command::SetMode(mode) => {
                let index = self.tabs.active_index();
                self.tabs.set_mode(index, mode);
                let effective = self.tabs.active().mode;
                self.prefs.update(|prefs| {
                    if let Some(path) = self.tabs.active().editor.document().path() {
                        prefs
                            .session
                            .tab_modes
                            .insert(path.to_string_lossy().into_owned(), effective.as_setting().to_owned());
                    }
                });
                self.sync_session();
            }
        }
    }
}
