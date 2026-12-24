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
        let document_name = self.document_name(self.tabs.active());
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
            can_view: active.is_markdown() && !active.is_large() || active.is_viewer() || active.is_table(),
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
            has_file: document.path().is_some(),
            can_reopen: !self.closed_tabs.is_empty(),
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
        let session = &self.prefs.get().session;
        let recent = crate::crisol_menu_rows::RecentEntries {
            files: &session.recent_files,
            folders: &session.recent_workspaces,
        };
        // On a narrow window the history buttons would cover the window controls; the Go
        // menu and Alt+Left/Right still navigate.
        let show_history = ui.clip_rect().width() >= 760.0;
        let panel_available = self.sidebar_available();
        let options = crate::crisol_menus::ViewOptions {
            theme: self.theme_id,
            follow_system: self.follow_system,
            outline: self.prefs.get().session.outline_open,
        };
        let mut left_command = None;
        let mut right_command = None;

        let result = crate::crisol_title_bar::show_title_bar(
            ui,
            &mut self.crisol_icons,
            &bar,
            |ui, icons| {
                crate::crisol_menus::show_menus(ui, icons, &state, &recent, &options, &mut left_command);
                if !show_history {
                    return;
                }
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
                if panel_available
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
        let untitled = self.t("Untitled");
        let mut infos = self.tabs.infos(&mut self.icons, light, &untitled);
        let start = self.t("Start");
        for (info, tab) in infos.iter_mut().zip(self.tabs.tabs()) {
            if tab.shows_welcome() {
                info.label.clone_from(&start);
            }
        }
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
        let welcome = tab.shows_welcome();
        let can_split = !welcome && ((tab.is_markdown() && !tab.is_large()) || tab.is_table());
        let can_view = can_split || tab.is_viewer();
        let can_edit = !welcome && !tab.is_viewer();
        let close_label = self.t("Close");
        let new_label = self.t("New tab");
        let more_label = self.t("Tab actions");
        let view_label = self.t("Read");
        let editor_label = self.t("Edit");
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
        let segments = [
            crate::mode_switch::ModeSegment {
                mode: mdview_ui::ViewMode::View,
                icon: "eye",
                label: &view_label,
                enabled: can_view,
            },
            crate::mode_switch::ModeSegment {
                mode: mdview_ui::ViewMode::Edit,
                icon: "edit",
                label: &editor_label,
                enabled: can_edit,
            },
            crate::mode_switch::ModeSegment {
                mode: mdview_ui::ViewMode::Split,
                icon: "split",
                label: &split_label,
                enabled: can_split,
            },
        ];
        // Labels give way to the tabs on a narrow strip.
        let mode_labels = strip_rect.width() >= 620.0;
        let switch_width: f32 = crate::mode_switch::segment_widths(ui.ctx(), &segments, mode_labels)
            .iter()
            .sum();
        let controls_width = 80.0 + if welcome { 0.0 } else { switch_width };
        // Crisol scrolls the active tab into view when it changes, not when the window gets
        // narrower. A new identity per width step makes it look again.
        let width_step = (strip_rect.width() / 40.0) as i32;
        let builder = egui::UiBuilder::new()
            .id_salt(("mdview_tab_strip", width_step))
            .max_rect(strip_rect);
        let event = ui
            .scope_builder(builder, |ui| {
                crisol::show_tab_strip(
                    ui,
                    &mut self.crisol_icons,
                    &items,
                    active,
                    &close_label,
                    controls_width,
                    |ui, icons| {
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
                        // The start page has no mode to choose.
                        if !welcome
                            && let Some(mode) =
                                crate::mode_switch::show_mode_switch(ui, icons, &segments, Some(mode), mode_labels)
                        {
                            controls_command = Some(Command::SetMode(mode));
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
}

fn crisp_tab_icon(id: egui::TextureId) -> crisol::TabIcon<'static> {
    crisol::TabIcon::Texture(id)
}
