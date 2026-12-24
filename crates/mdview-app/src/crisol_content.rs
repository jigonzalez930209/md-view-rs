//! Crisol central content and foreground overlays.
//!
//! The workbench shell owns panel placement; this module draws the document surface and
//! the application dialogs that sit above it.

use crate::app::MdViewApp;
use crisol::egui;

impl MdViewApp {
    pub(crate) fn crisol_central(&mut self, ui: &mut egui::Ui) {
        let panel = ui.clip_rect();
        let content = egui::Rect::from_min_max(
            egui::pos2(panel.left() + 5.0, panel.top()),
            egui::pos2((panel.right() - 5.0).max(panel.left() + 5.0), panel.bottom()),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
            self.crisol_central_inner(ui);
        });
    }

    fn crisol_central_inner(&mut self, ui: &mut egui::Ui) {
        let mut welcome_command = None;
        let mut preview_output = None;
        let mut math_open = None;
        self.show_conflict(ui);
        if self.tabs.active().shows_welcome() {
            let session = &self.prefs.get().session;
            welcome_command = mdview_ui::show_welcome(
                ui,
                &mut self.crisol_icons,
                &mdview_ui::WelcomeView {
                    translations: &self.translations,
                    lang: self.lang,
                    recent_files: &session.recent_files,
                    recent_folders: &session.recent_workspaces,
                    shortcut: &crate::editor_pane::chord_label,
                },
            );
        } else if self.tabs.active().is_viewer() {
            self.show_viewer_document(ui);
        } else {
            if self.tabs.active().is_markdown() && self.tabs.active().is_large() {
                ui.label(
                    egui::RichText::new(self.t("Preview disabled for large files."))
                        .small()
                        .color(ui.visuals().warn_fg_color),
                );
            }
            match self.tabs.active().mode {
                mdview_ui::ViewMode::Edit => {
                    let menu_open = self.keyboard_menu.open || self.math_editor.is_some();
                    let (translations, lang) = (&self.translations, self.lang);
                    let t = |source: &str| translations.t(lang, source);
                    let editor = self.tabs.editor_mut();
                    editor.set_split_mode(false);
                    editor.set_ignore_input(menu_open);
                    math_open = crate::editor_pane::show_editor_pane(ui, editor, &mut self.icons, &t, menu_open);
                    editor.take_user_scroll();
                    if editor.is_at_end() && editor.scrolling_recently(std::time::Duration::from_millis(350)) {
                        log::debug!(
                            "editor scroll end mode=edit wrap={} offset={:.1} max={:.1} clearance={:.1}",
                            editor.status().wrap,
                            editor.scroll_offset(),
                            editor.max_scroll_offset(),
                            editor.bottom_clearance()
                        );
                    }
                }
                mdview_ui::ViewMode::View if self.tabs.active().is_table() => {
                    let index = self.tabs.active_index();
                    self.show_grid_pane(ui, index);
                }
                mdview_ui::ViewMode::View => {
                    let theme = mdview_theme::Theme::for_id(self.effective_theme);
                    let light = self.theme == mdview_theme::ThemeMode::Light;
                    let base = self
                        .tabs
                        .active()
                        .editor
                        .document()
                        .path()
                        .and_then(std::path::Path::parent)
                        .map(std::path::Path::to_path_buf);
                    let edit_label = self.t("Edit equation");
                    let copy_label = self.t("Copy");
                    let tab = self.tabs.active_mut();
                    tab.ensure_preview();
                    tab.preview.set_math_edit_label(&edit_label);
                    tab.preview.set_copy_label(&copy_label);
                    tab.preview.set_reading_style(
                        self.prefs.get().reading.margins(),
                        self.prefs.get().reading.typography(),
                    );
                    preview_output = Some(tab.preview.show_with_media(
                        ui,
                        &tab.preview_source,
                        &theme,
                        light,
                        base,
                        &mut self.media,
                    ));
                    let end_key = !self.search.open
                        && !self.settings_open
                        && !self.palette.open
                        && !self.dialogs.is_open()
                        && ui.ctx().input(|input| input.key_pressed(egui::Key::End));
                    if end_key {
                        tab.preview.scroll_to_end();
                        ui.ctx().request_repaint();
                    }
                    if tab.preview.take_end_request() {
                        let metrics = tab.preview.scroll_metrics();
                        log::debug!(
                            "preview end via End offset={:.1} max={:.1} last_bottom={:.1} content={:.1}",
                            metrics.offset,
                            metrics.max_offset,
                            metrics.last_block_bottom,
                            metrics.content_height
                        );
                    }
                    if tab.preview.take_user_scroll() && tab.preview.is_at_end() {
                        let metrics = tab.preview.scroll_metrics();
                        log::debug!(
                            "preview scroll end offset={:.1} max={:.1} last_bottom={:.1} content={:.1}",
                            metrics.offset,
                            metrics.max_offset,
                            metrics.last_block_bottom,
                            metrics.content_height
                        );
                    }
                }
                mdview_ui::ViewMode::Split => {
                    let index = self.tabs.active_index();
                    self.show_split(ui, index);
                }
            }
        }
        if let Some(command) = welcome_command {
            self.handle_command(ui.ctx(), command);
        }
        if let Some(output) = preview_output {
            if let Some(lightbox) = output.lightbox.clone() {
                log::debug!("lightbox open alt={}", lightbox.alt);
                self.lightbox = Some(crate::lightbox::LightboxState::new(lightbox.request, lightbox.alt));
            }
            self.handle_preview_output(output, ui.ctx());
        }
        if let Some((editor, open)) = math_open {
            self.open_math_editor(editor, open);
        }
    }

    pub(crate) fn show_overlays(&mut self, ctx: &egui::Context) {
        if self.settings_open {
            let view = mdview_ui::SettingsView {
                theme_id: self.theme_id,
                follow_system: self.follow_system,
                language: self.language,
                zoom: ctx.zoom_factor(),
                reading_margins: self.prefs.get().reading.margins(),
                typography: self.prefs.get().reading.typography(),
                wrap: self.prefs.get().editor.wrapping(),
                line_numbers: self.tabs.editor().status().line_numbers,
                sync_scroll: self.prefs.get().editor.sync_scroll,
                editor_style: self.prefs.get().editor.style(),
                remote_images: self.prefs.get().media.remote_images,
                private_networks: self.prefs.get().media.private_networks,
                animate_svg: self.prefs.get().media.animate_svg,
                reduce_motion: self.prefs.get().media.reduce_motion,
                show_hidden: self.sidebar.show_hidden,
                respect_gitignore: self.sidebar.respect_gitignore,
                log_bytes: crate::logging::log_bytes(),
                auto_updates: self.prefs.get().updates.auto,
            };
            self.show_settings_flow(ctx, view);
        }
        self.show_math_editor_flow(ctx);
        self.show_palette_flow(ctx);
        if self.about_open {
            let title = self.t("About MD View");
            let close = self.t("Close");
            let description = self.t("A native Markdown and text editor.");
            let version = format!("{} {}", self.t("Version"), env!("CARGO_PKG_VERSION"));
            crisol::components::Dialog::new("mdview_about", &title, &mut self.about_open)
                .width(400.0)
                .close(&close)
                .show(ctx, |ui| {
                    ui.heading("MD View");
                    ui.label(description);
                    ui.add_space(8.0);
                    ui.label(version);
                    ui.label("Rust + egui + Crisol");
                });
        }
        if self.close_prompt_open {
            self.show_close_prompt(ctx);
        }
        self.show_tab_close_prompt(ctx);
        self.show_lightbox(ctx);
        self.show_search_ui(ctx);
        self.show_keyboard_menu(ctx);
        self.show_update_dialog(ctx);
        if let Some(job) = &self.pending_load {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
            let title = self.t("Opening file…");
            let detail = job.path().display().to_string();
            let cancel = self.t("Cancel");
            let progress = job.progress();
            let cancelled = crisol::show_progress(ctx, &title, &detail, progress, &cancel);
            if cancelled && let Some(job) = self.pending_load.take() {
                job.cancel();
            }
        }
        self.show_diff(ctx);
    }
}
