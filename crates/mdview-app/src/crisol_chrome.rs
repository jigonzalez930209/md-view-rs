//! Crisol title bar, tab strip, and status bar.
//!
//! These panels use Crisol's chrome primitives while MD View keeps the document and
//! application state that fills them.

use crisol::egui;
use mdview_theme::ThemeMode;
use mdview_ui::Command;

use crisol::components::IconComponent as _;

use crate::app::MdViewApp;

impl MdViewApp {
    pub(crate) fn crisol_title_bar(&mut self, ui: &mut egui::Ui) -> Vec<Command> {
        let document = self.tabs.editor().document();
        let document_name = document.display_name();
        let dirty = document.is_dirty();
        let workspace_name = self
            .workspace
            .as_ref()
            .map(|workspace| workspace.root_entry().name.clone());
        let active = self.tabs.active();
        let state = mdview_ui::TitleBarState {
            translations: &self.translations,
            lang: self.lang,
            document_name: &document_name,
            dirty,
            mode: active.mode,
            is_markdown: active.is_markdown() || active.viewer_name().is_some() || active.is_table(),
            can_view: active.is_markdown() || active.is_viewer() || active.is_table(),
            can_edit: !active.is_viewer(),
            can_split: (active.is_markdown() && !active.is_large()) || active.is_table(),
            sidebar_open: self.sidebar.open,
            workspace_open: self.workspace.is_some(),
            workspace_name: workspace_name.as_deref(),
            sync_scroll: self.prefs.get().editor.sync_scroll,
            wrap: self.tabs.editor().status().wrap,
            line_numbers: self.tabs.editor().status().line_numbers,
            maximized: crisol::is_maximized(ui.ctx()),
            can_back: self.history.can_back(),
            can_forward: self.history.can_forward(),
            search_open: self.search.open,
        };
        let can_back = state.can_back;
        let can_forward = state.can_forward;
        let sidebar_open = state.sidebar_open;
        let workspace_open = state.workspace_open;
        let search_open = state.search_open;
        let settings_open = self.settings_open;
        let palette_open = self.palette.open;

        let open_folder = self.t("Open Folder");
        let mut bar = crisol::TitleBar::new(&document_name);
        bar.dirty = dirty;
        bar.maximized = state.maximized;
        if !workspace_open {
            bar.pill = Some(crisol::Pill {
                icon: "folder-open",
                label: &open_folder,
                tooltip: &open_folder,
            });
        }

        let back_tooltip = self.t("Back");
        let forward_tooltip = self.t("Forward");
        let settings_tooltip = self.t("Settings");
        let palette_tooltip = self.t("Command Palette");
        let search_tooltip = self.t("Search");
        let explorer_tooltip = self.t("Explorer");
        let mut left_command = None;
        let mut right_command = None;

        let result = crate::crisol_title_bar::show_title_bar(
            ui,
            &mut self.crisol_icons,
            &bar,
            |ui, icons| {
                crate::crisol_menus::show_menus(ui, icons, &state, &mut left_command);
                if crisol::components::IconButton::new("back", &back_tooltip)
                    .enabled(can_back)
                    .show(ui, icons)
                    .clicked()
                {
                    left_command = Some(Command::Back);
                }
                if crisol::components::IconButton::new("forward", &forward_tooltip)
                    .enabled(can_forward)
                    .show(ui, icons)
                    .clicked()
                {
                    left_command = Some(Command::Forward);
                }
            },
            |ui, icons| {
                if crisol::components::IconButton::new("settings", &settings_tooltip)
                    .active(settings_open)
                    .show(ui, icons)
                    .clicked()
                {
                    right_command = Some(Command::Settings);
                }
                if crisol::components::IconButton::new("command", &palette_tooltip)
                    .active(palette_open)
                    .show(ui, icons)
                    .clicked()
                {
                    right_command = Some(Command::CommandPalette);
                }
                if crisol::components::IconButton::new("search", &search_tooltip)
                    .active(search_open)
                    .show(ui, icons)
                    .clicked()
                {
                    right_command = Some(Command::Search);
                }
                if workspace_open
                    && crisol::components::IconButton::new("sidebar", &explorer_tooltip)
                        .active(sidebar_open)
                        .show(ui, icons)
                        .clicked()
                {
                    right_command = Some(Command::ToggleSidebar);
                }
            },
        );
        if let Some(action) = result.window {
            crisol::apply_window_action(ui.ctx(), action);
        }
        if result.pill_clicked {
            left_command = Some(Command::OpenFolder);
        }
        left_command.or(right_command).into_iter().collect()
    }

    pub(crate) fn crisol_tab_strip(&mut self, ui: &mut egui::Ui) -> Vec<Command> {
        let light = self.theme == ThemeMode::Light;
        let infos = self.tabs.infos(&mut self.icons, light);
        let mut items = Vec::with_capacity(infos.len());
        for info in &infos {
            let icon = self
                .icons
                .texture(ui.ctx(), &info.icon, light)
                .map(|texture| crisp_tab_icon(texture.id()));
            items.push(crisol::TabItem {
                label: &info.label,
                icon: icon.unwrap_or(crisol::TabIcon::None),
                dirty: info.dirty,
                warning: info.conflict,
                missing: info.missing,
            });
        }

        let active = self.tabs.active_index();
        let tab = self.tabs.active();
        let mode = tab.mode;
        let can_view = tab.is_markdown() || tab.is_viewer() || tab.is_table();
        let can_edit = !tab.is_viewer();
        let can_split = (tab.is_markdown() && !tab.is_large()) || tab.is_table();
        let selected_mode = match mode {
            mdview_ui::ViewMode::View => 0,
            mdview_ui::ViewMode::Edit => 1,
            mdview_ui::ViewMode::Split => 2,
        };
        let close_label = self.t("Close");
        let new_label = self.t("New tab");
        let quick_open_label = self.t("Quick Open");
        let more_label = self.t("Tab actions");
        let view_label = self.t("View");
        let editor_label = self.t("Editor");
        let split_label = self.t("Split");
        let close_tab_label = self.t("Close Tab");
        let close_others_label = self.t("Close Other Tabs");
        let move_left_label = self.t("Move Tab Left");
        let move_right_label = self.t("Move Tab Right");
        let save_label = self.t("Save");
        let reveal_label = self.t("Open Containing Folder");
        let has_path = tab.editor.document().path().is_some();

        let mut controls_command = None;
        let panel_rect = ui.clip_rect();
        ui.painter().rect_filled(panel_rect, 0.0, ui.visuals().window_fill);
        // Crisol's strip reserves 8 pt on the left and 2 pt on the right. Shift the strip
        // so the first tab starts 5 pt from the window edge and the controls end 5 pt in.
        let strip_rect = egui::Rect::from_min_max(
            egui::pos2(panel_rect.left() - 3.0, panel_rect.top()),
            egui::pos2(panel_rect.right() - 3.0, panel_rect.bottom()),
        );
        let event = ui
            .scope_builder(egui::UiBuilder::new().max_rect(strip_rect), |ui| {
                crisol::show_tab_strip(
                    ui,
                    &mut self.crisol_icons,
                    &items,
                    active,
                    &close_label,
                    276.0,
                    |ui, icons| {
                        if crisol::components::IconButton::new("history", &quick_open_label)
                            .size(crisol::components::IconButtonSize::Tool)
                            .show(ui, icons)
                            .clicked()
                        {
                            controls_command = Some(Command::QuickOpen);
                        }
                        let response = crisol::tool_button_response(ui, icons, "more", false, false);
                        if response.is_pointer_button_down_on() {
                            log::debug!("tab overflow pressed");
                        }
                        egui::Popup::menu(&response).show(|ui| {
                            crisol::compact_menu(ui);
                            ui.set_min_width(210.0);
                            if ui.button(&close_tab_label).clicked() {
                                controls_command = Some(Command::CloseTab);
                                ui.close();
                            }
                            if ui.button(&close_others_label).clicked() {
                                controls_command = Some(Command::CloseOtherTabs);
                                ui.close();
                            }
                            ui.separator();
                            if ui.button(&move_left_label).clicked() {
                                controls_command = Some(Command::MoveTabLeft);
                                ui.close();
                            }
                            if ui.button(&move_right_label).clicked() {
                                controls_command = Some(Command::MoveTabRight);
                                ui.close();
                            }
                            ui.separator();
                            if ui.add_enabled(has_path, egui::Button::new(&reveal_label)).clicked() {
                                controls_command = Some(Command::RevealActive);
                                ui.close();
                            }
                            if ui.button(&save_label).clicked() {
                                controls_command = Some(Command::Save);
                                ui.close();
                            }
                        });
                        response.on_hover_text(&more_label);
                        if crisol::components::IconButton::new("plus", &new_label)
                            .size(crisol::components::IconButtonSize::Tool)
                            .show(ui, icons)
                            .clicked()
                        {
                            controls_command = Some(Command::New);
                        }
                        let segments = [
                            crisol::Segment {
                                icon: "eye",
                                tooltip: &view_label,
                                enabled: can_view,
                            },
                            crisol::Segment {
                                icon: "edit",
                                tooltip: &editor_label,
                                enabled: can_edit,
                            },
                            crisol::Segment {
                                icon: "split",
                                tooltip: &split_label,
                                enabled: can_split,
                            },
                        ];
                        if let Some(index) =
                            crisol::segmented(ui, icons, "mdview_mode_switch", &segments, selected_mode)
                        {
                            controls_command = Some(Command::SetMode(match index {
                                0 => mdview_ui::ViewMode::View,
                                1 => mdview_ui::ViewMode::Edit,
                                _ => mdview_ui::ViewMode::Split,
                            }));
                        }
                    },
                )
            })
            .inner;
        match event {
            Some(crisol::TabEvent::Select(index)) => {
                self.tabs.set_active(index);
                self.update_title(ui.ctx());
            }
            Some(crisol::TabEvent::Close(index)) => self.close_tab(index, ui.ctx()),
            _ => {}
        }
        controls_command.into_iter().collect()
    }

    pub(crate) fn crisol_status_bar(&mut self, ui: &mut egui::Ui) {
        let document = self.tabs.editor().document();
        let status = self.tabs.editor().status();
        let viewer = self.tabs.active().viewer_name();
        let full_path = document
            .path()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| self.t("No file open"));
        let path = crisol::ellipsize_start(&full_path, 48);
        let mut left = vec![crisol::StatusItem::new(path).tooltip(full_path)];
        left.push(crisol::StatusItem::new(if let Some(viewer) = viewer {
            viewer.to_owned()
        } else if document.is_dirty() {
            self.t("Modified")
        } else {
            self.t("Saved")
        }));
        if viewer.is_none() {
            left.push(crisol::StatusItem::new(format!(
                "{} {}, {} {}",
                self.t("Ln"),
                status.line + 1,
                self.t("Col"),
                status.column + 1
            )));
            if status.selection_chars > 0 {
                left.push(crisol::StatusItem::new(format!(
                    "{} {}",
                    self.t("Sel"),
                    status.selection_chars
                )));
            }
        }

        let extension = document
            .path()
            .and_then(|path| path.extension())
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_uppercase)
            .unwrap_or_else(|| self.t("Image"));
        let mut right = Vec::new();
        right.push(crisol::StatusItem::new(if viewer.is_some() {
            extension
        } else {
            status.encoding.label().to_owned()
        }));
        if viewer.is_none() {
            right.push(crisol::StatusItem::new(status.eol.label()));
            right.push(crisol::StatusItem::new(status.indentation.label()));
            right.push(crisol::StatusItem::new(status.language.clone()));
        }
        if status.large_mode {
            right.push(crisol::StatusItem::new(self.t("Large file")).warning());
        }
        if status.wrap {
            right.push(crisol::StatusItem::new(self.t("Wrap")));
        }
        let panel = ui.clip_rect();
        let content = egui::Rect::from_min_max(
            egui::pos2(panel.left() + 5.0, panel.top()),
            egui::pos2((panel.right() - 5.0).max(panel.left() + 5.0), panel.bottom()),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
            crisol::show_status_bar(ui, &left, &right);
        });
    }
}

fn crisp_tab_icon(id: egui::TextureId) -> crisol::TabIcon<'static> {
    crisol::TabIcon::Texture(id)
}
