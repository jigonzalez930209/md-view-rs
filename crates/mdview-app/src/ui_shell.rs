//! Workbench panel helpers shared by the Crisol shell.

use crate::app::MdViewApp;
use crate::sidebar::SidebarView;
use crisol::egui;

impl MdViewApp {
    /// Draw the explorer contents inside the shell-provided panel.
    pub(crate) fn show_sidebar_content(&mut self, ui: &mut egui::Ui) {
        if !self.sidebar.should_show(self.sidebar_available()) {
            return;
        }
        self.sidebar.width = ui.available_width();
        if self.workspace.is_none() {
            self.show_outline(ui);
            return;
        }
        if self.outline_visible() {
            let height = ui.available_height();
            egui::Panel::bottom("mdview_outline_panel")
                .resizable(true)
                .default_size((height * 0.4).max(120.0))
                .size_range(90.0..=(height * 0.75).max(120.0))
                .frame(egui::Frame::new().fill(ui.visuals().window_fill))
                .show(ui, |ui| self.show_outline(ui));
        }
        self.show_explorer(ui);
    }

    fn show_explorer(&mut self, ui: &mut egui::Ui) {
        let mut events = Vec::new();
        let active = self.active_document_path();
        let external = self.external_document_paths();
        if let Some(workspace) = &mut self.workspace {
            events = self.sidebar.show(
                ui,
                workspace,
                SidebarView {
                    translations: &self.translations,
                    lang: self.lang,
                    icons: &mut self.crisol_icons,
                    light: self.theme == mdview_theme::ThemeMode::Light,
                    active: active.as_deref(),
                    external: &external,
                },
            );
        }
        for event in &events {
            self.handle_sidebar_event(event, ui.ctx());
        }
        if let Some(workspace) = &self.workspace
            && let Some(warning) = workspace.watcher_warning()
        {
            ui.ctx().request_repaint();
            log::debug!("workspace watcher: {warning}");
        }
    }

    pub(crate) fn show_conflict(&mut self, ui: &mut egui::Ui) {
        let index = self.tabs.active_index();
        let name = self.tabs.active().editor.document().display_name();
        if self.tabs.active().missing {
            match crate::conflict::show_missing_bar(ui, &name, &self.translations, self.lang) {
                Some(crate::conflict::MissingAction::SaveAs) => self.ask_save_as(crate::app::DialogThen::SaveAs),
                Some(crate::conflict::MissingAction::KeepEditing) => {
                    if let Some(tab) = self.tabs.tab_mut(index) {
                        tab.missing = false;
                    }
                    ui.ctx().request_repaint();
                }
                None => {}
            }
            return;
        }
        if !self.tabs.active().conflict {
            return;
        }
        if let Some(action) = crate::conflict::show_conflict_bar(ui, &name, &self.translations, self.lang) {
            self.confirm_conflict(index, action, ui.ctx());
        }
    }

    pub(crate) fn show_diff(&mut self, ctx: &egui::Context) {
        let Some(diff) = &mut self.diff else {
            return;
        };
        let name = self
            .tabs
            .tabs()
            .get(diff.index)
            .map(|tab| tab.editor.document().display_name())
            .unwrap_or_default();
        crate::conflict::show_diff_window(ctx, &name, &diff.mine, &diff.disk, &mut diff.open);
        if !diff.open {
            self.diff = None;
        }
    }

    pub(crate) fn poll_workspace(&mut self, ctx: &egui::Context) {
        let (changed, paths) = if let Some(workspace) = &mut self.workspace {
            let changed = workspace.poll();
            (changed, workspace.take_changed_paths())
        } else {
            (false, Vec::new())
        };
        if changed {
            ctx.request_repaint();
        }
        if self
            .workspace
            .as_ref()
            .is_some_and(mdview_workspace::Workspace::is_polling)
        {
            // No native watcher: the fallback rescans loaded folders about once a second.
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
        self.reconcile_paths(&paths, ctx);
        self.poll_open_files(ctx);
    }
}
