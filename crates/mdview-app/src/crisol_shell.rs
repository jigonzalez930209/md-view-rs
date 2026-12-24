//! Crisol workbench integration.
//!
//! Crisol owns the window chrome, the panel order, the tab strip, and the status bar.
//! MD View keeps the document engine, the explorer model, and the application overlays.

use crisol::egui;
use std::time::Instant;

use crisol::core::settings::SaveStatus;
use mdview_ui::Command;

use crate::app::MdViewApp;

/// Apply the Crisol theme that matches an MD View theme identifier.
///
/// Both projects use the same nine stable identifiers and token values. Installing the
/// Crisol theme keeps its components, the native chrome, and the document surfaces on
/// one token set while MD View keeps its reading fonts.
pub(crate) fn apply_theme(ctx: &egui::Context, id: mdview_theme::ThemeId) {
    mdview_theme::add_reading_fonts(ctx);
    mdview_theme::add_cjk_fallback(ctx);
    let theme = crisol::ThemeId::from_setting(id.as_setting());
    crisol::theme::apply_id(ctx, theme);
    // Glyphs on whole device pixels: sub-pixel binning smears stems over two
    // pixels at fractional scales (zoom 110%, a 1.25 desktop factor) and the text
    // reads blurry. Hinting keeps outlines on the pixel grid at every size.
    ctx.all_styles_mut(|style| {
        // Crisol's 11 pt small text is hard to read in descriptions and results.
        if let Some(small) = style.text_styles.get_mut(&egui::TextStyle::Small) {
            small.size = small.size.max(12.0);
        }
        style.visuals.text_options.subpixel_binning = false;
        style.visuals.text_options.font_hinting = true;
    });
}

impl crisol::app::WorkbenchApp for MdViewApp {
    type Command = Command;

    fn sidebar_visible(&self) -> bool {
        self.sidebar.should_show(self.sidebar_available())
    }

    fn tab_strip_visible(&self) -> bool {
        true
    }

    fn status_bar_visible(&self) -> bool {
        true
    }

    fn sidebar_width(&self) -> f32 {
        self.sidebar.width
    }

    fn title_bar(&mut self, ui: &mut egui::Ui) -> Vec<Self::Command> {
        self.crisol_title_bar(ui)
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) -> Vec<Self::Command> {
        self.show_sidebar_content(ui);
        Vec::new()
    }

    fn tab_strip(&mut self, ui: &mut egui::Ui) -> Vec<Self::Command> {
        self.crisol_tab_strip(ui)
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) -> Vec<Self::Command> {
        self.crisol_status_bar(ui);
        Vec::new()
    }

    fn central(&mut self, ui: &mut egui::Ui) -> Vec<Self::Command> {
        self.crisol_central(ui);
        Vec::new()
    }

    fn overlays(&mut self, ui: &mut egui::Ui) -> Vec<Self::Command> {
        self.show_overlays(ui.ctx());
        Vec::new()
    }
}

impl crisol::eframe::App for MdViewApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut crisol::eframe::Frame) {
        self.frame_started = Instant::now();
        self.poll_load(ctx);
        self.poll_workspace(ctx);
        if self.follow_system {
            let system_dark = ctx
                .input(|input| input.raw.system_theme)
                .is_some_and(|theme| theme == egui::Theme::Dark);
            if system_dark != self.last_system_dark {
                self.resolve_theme(ctx);
            }
        }
        mdview_theme::set_reduced_motion(ctx, self.prefs.get().media.reduce_motion);
        let media = self.prefs.get().media.clone();
        self.media.set_policy(crate::media_runtime::MediaPolicy {
            remote_images: media.remote_images,
            private_networks: media.private_networks,
        });
        self.media.set_playing(media.animate_svg);
        self.media.set_reduced_motion(media.reduce_motion);
        self.media.poll(ctx);
        self.poll_updates(ctx);
        let mut forwarded = self
            .primary
            .as_ref()
            .map(crate::single_instance::Primary::take_paths)
            .unwrap_or_default();
        forwarded.extend(mdview_macos::take_opened_paths());
        for path in forwarded {
            self.handle_external_path(&path, ctx);
        }
        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        for file in dropped {
            let path = file.path();
            if !path.as_os_str().is_empty() {
                self.handle_external_path(path, ctx);
            }
        }
        if self.last_window_poll.elapsed() >= std::time::Duration::from_secs(1) {
            self.last_window_poll = Instant::now();
            if let Some(rect) = ctx.input(|input| input.viewport().inner_rect) {
                let maximized = crisol::is_maximized(ctx);
                self.prefs.update(|prefs| {
                    prefs.window.maximized = maximized;
                    // Keep the size to go back to, not the size of the screen.
                    if !maximized {
                        prefs.window.width = rect.width();
                        prefs.window.height = rect.height();
                    }
                });
            }
        }

        self.handle_dialog_answers(ctx);
        self.poll_outline(ctx);

        let tick = self.prefs.tick(Instant::now());
        if let Some(deadline) = tick.next_deadline {
            ctx.request_repaint_after(deadline.saturating_duration_since(Instant::now()));
        }
        if let SaveStatus::Failed(error) = tick.status {
            log::error!("settings save failed: {error}");
        }

        self.handle_shortcuts(ctx);
        self.handle_close_request(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut crisol::eframe::Frame) {
        self.update_title(ui.ctx());
        let commands = crisol::app::show_workbench(ui, self);
        for command in commands {
            self.handle_command(ui.ctx(), command);
        }
        self.dialogs.show_pending(Some(&*frame));
        self.perf.record(self.frame_started.elapsed());
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        mdview_theme::Theme::for_id(self.effective_theme)
            .background
            .to_normalized_gamma_f32()
    }

    fn on_exit(&mut self, _gl: Option<&crisol::eframe::glow::Context>) {
        self.sync_session();
        if let Err(error) = self.prefs.flush() {
            log::error!("settings flush failed: {error}");
        }
    }
}
