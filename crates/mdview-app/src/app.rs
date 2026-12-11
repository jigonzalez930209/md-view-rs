//! The eframe application shell.

use crisol::egui;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crisol::core::settings::{Location, SettingsStore};
use crisol::dialogs::{Dialogs, FileDialog, Message, MessageButtons, MessageLevel};
use mdview_i18n::{LanguagePreference, Translations};
use mdview_theme::{ThemeId, ThemeMode};
use mdview_workspace::Workspace;

use crate::cli::CliAction;
use crate::document_ops::DiffState;
use crate::media_runtime::{MediaPolicy, MediaRuntime};
use crate::settings::Prefs;
use crate::sidebar::Sidebar;
use crate::single_instance::Primary;
use crate::tabs::TabSet;

/// The continuation attached to a native dialog request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DialogThen {
    Open,
    OpenFolder,
    SaveAs,
    SaveAsClose,
    ReloadConflict(usize),
    KeepMineConflict(usize),
    Ignored,
}

/// The MD View application.
pub struct MdViewApp {
    pub(crate) prefs: SettingsStore<Prefs>,
    pub(crate) translations: Translations,
    pub(crate) lang: mdview_i18n::Lang,
    pub(crate) theme: ThemeMode,
    pub(crate) theme_id: ThemeId,
    pub(crate) effective_theme: ThemeId,
    pub(crate) follow_system: bool,
    pub(crate) last_system_dark: bool,
    pub(crate) settings_open: bool,
    pub(crate) palette: crisol::PaletteState,
    pub(crate) palette_files: bool,
    pub(crate) update: Option<crate::updater::UpdateState>,
    /// The launch-time background check and download, while it runs.
    pub(crate) auto_update: Option<crate::updater::AutoUpdate>,
    pub(crate) language: LanguagePreference,
    pub(crate) tabs: TabSet,
    pub(crate) dialogs: Dialogs<DialogThen>,
    pub(crate) about_open: bool,
    pub(crate) close_prompt_open: bool,
    /// Holds close requests while documents are dirty (crisol's unsaved-changes guard).
    pub(crate) close_guard: crisol::app::CloseGuard,
    pub(crate) window_title: String,
    pub(crate) primary: Option<Primary>,
    pub(crate) pending_load: Option<crate::load_job::LoadJob>,
    pub(crate) workspace: Option<Workspace>,
    pub(crate) sidebar: Sidebar,
    pub(crate) diff: Option<DiffState>,
    pub(crate) disk_poller: crate::document_ops::disk_poll::DiskPoller,
    pub(crate) last_window_poll: Instant,
    pub(crate) media: MediaRuntime,
    pub(crate) icons: mdview_ui::MaterialIcons,
    pub(crate) crisol_icons: crisol::Icons,
    pub(crate) quick_open_paths: Vec<std::path::PathBuf>,
    pub(crate) perf: crate::perf::FrameMetrics,
    pub(crate) frame_started: Instant,
    pub(crate) lightbox: Option<crate::lightbox::LightboxState>,
    pub(crate) history: crate::history::HistoryState,
    pub(crate) search: crate::search::SearchState,
    pub(crate) keyboard_menu: crisol::KeyboardMenuState,
    pub(crate) math_editor: Option<crate::math_flow::MathSession>,
}

impl MdViewApp {
    /// Build the application and apply persisted settings.
    pub fn new(
        cc: &crisol::eframe::CreationContext<'_>,
        startup: CliAction,
        primary: Option<Primary>,
        wake_slot: Arc<Mutex<Option<egui::Context>>>,
    ) -> Self {
        if let Ok(mut slot) = wake_slot.lock() {
            *slot = Some(cc.egui_ctx.clone());
        }
        let (prefs, report) = SettingsStore::<Prefs>::open(Location::Auto);
        if report.has_problems() {
            log::warn!("settings: {report:?}");
        }
        let snapshot = prefs.get().clone();
        let theme_id = snapshot.theme_id();
        let follow_system = snapshot.follow_system();
        let system_dark = cc
            .egui_ctx
            .input(|input| input.raw.system_theme)
            .is_some_and(|theme| theme == egui::Theme::Dark);
        let effective_theme = if follow_system {
            theme_id.follow_system(system_dark)
        } else {
            theme_id
        };
        let theme = effective_theme.mode();
        let language = snapshot.language_preference();
        let translations = if language == LanguagePreference::Pseudo {
            Translations::with_pseudo()
        } else {
            Translations::new()
        };
        let lang = translations.lang(language);
        let dialogs = {
            let ctx = cc.egui_ctx.clone();
            Dialogs::new(Arc::new(move || ctx.request_repaint()))
        };

        let mut tabs = TabSet::new(
            theme == ThemeMode::Light,
            snapshot.editor.wrap,
            snapshot.editor.line_numbers,
        );
        tabs.set_style(snapshot.editor.style());
        let sidebar = Sidebar::new(
            snapshot.session.sidebar_width,
            snapshot.session.show_hidden,
            snapshot.session.respect_gitignore,
        );
        let mut crisol_icons = crisol::Icons::new();
        crisol_icons.register("logo", include_bytes!("../../../assets/icon.svg").to_vec());

        let mut app = Self {
            prefs,
            translations,
            lang,
            theme,
            theme_id,
            effective_theme,
            follow_system,
            last_system_dark: system_dark,
            settings_open: false,
            palette: crisol::PaletteState::default(),
            palette_files: false,
            update: None,
            auto_update: None,
            language,
            tabs,
            dialogs,
            about_open: false,
            close_prompt_open: false,
            close_guard: crisol::app::CloseGuard::new(),
            window_title: String::new(),
            primary,
            pending_load: None,
            workspace: None,
            sidebar,
            diff: None,
            disk_poller: {
                let ctx = cc.egui_ctx.clone();
                crate::document_ops::disk_poll::DiskPoller::spawn(std::time::Duration::from_secs(1), move || {
                    ctx.request_repaint();
                })
            },
            last_window_poll: Instant::now(),
            media: MediaRuntime::new(&cc.egui_ctx),
            icons: mdview_ui::MaterialIcons::new(),
            crisol_icons,
            quick_open_paths: Vec::new(),
            perf: crate::perf::FrameMetrics::default(),
            frame_started: Instant::now(),
            lightbox: None,
            history: crate::history::HistoryState::default(),
            search: crate::search::SearchState::default(),
            keyboard_menu: crisol::KeyboardMenuState::default(),
            math_editor: None,
        };

        crate::crisol_shell::apply_theme(&cc.egui_ctx, effective_theme);
        // Windows: drop the invisible resize border of the restored undecorated window
        // (black bands on the top and left with some drivers). No-op elsewhere.
        crisol::start_window_frame(cc);
        cc.egui_ctx
            .set_zoom_factor(((snapshot.appearance.zoom * 10.0).round() / 10.0).clamp(0.8, 2.0));
        crate::split_sync::configure_passes(&cc.egui_ctx);
        crate::pixel_snap::install(&cc.egui_ctx);
        let media = snapshot.media.clone();
        app.media.set_policy(MediaPolicy {
            remote_images: media.remote_images,
            private_networks: media.private_networks,
        });
        let width = snapshot.window.width.clamp(640.0, 10_000.0);
        let height = snapshot.window.height.clamp(420.0, 10_000.0);
        cc.egui_ctx
            .send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(width, height)));

        // The previous session always comes back; paths from the command line (a file
        // manager's "Open With") open on top of it instead of replacing it.
        app.restore_session(cc);
        if let CliAction::Run { paths } = startup {
            for path in &paths {
                app.handle_external_path(path, &cc.egui_ctx);
            }
        }

        app.update_title(&cc.egui_ctx);
        app.start_auto_update();
        app
    }

    pub(crate) fn t(&self, source: &str) -> String {
        self.translations.t(self.lang, source)
    }

    pub(crate) fn show_error(&mut self, description: impl Into<String>) {
        let description = description.into();
        log::error!("user-facing error: {description}");
        self.dialogs.ask_message(
            Message {
                level: MessageLevel::Error,
                title: self.t("Error").to_owned(),
                description,
                buttons: MessageButtons::Ok,
            },
            DialogThen::Ignored,
        );
    }

    pub(crate) fn ask_open(&mut self) {
        self.dialogs.ask(
            FileDialog::open()
                .title(self.t("Open file"))
                .filter("Markdown", &["md", "markdown"])
                .filter("Text", &["txt"])
                .filter(
                    "Source",
                    &[
                        "rs", "py", "js", "ts", "tsx", "jsx", "json", "toml", "yaml", "yml", "html", "css", "scss",
                        "xml", "sql", "sh", "c", "h", "cpp", "hpp", "cs", "go", "java", "kt", "swift", "php", "rb",
                        "lua",
                    ],
                ),
            DialogThen::Open,
        );
    }

    pub(crate) fn ask_open_folder(&mut self) {
        self.dialogs.ask(
            FileDialog::folder().title(self.t("Open folder")),
            DialogThen::OpenFolder,
        );
    }

    pub(crate) fn ask_save_as(&mut self, close_after: bool) {
        let name = if self.tabs.editor().document().path().is_some() {
            self.tabs.editor().document().display_name()
        } else {
            "untitled.md".to_owned()
        };
        self.dialogs.ask(
            FileDialog::save()
                .title(self.t("Save file"))
                .filter("Markdown", &["md", "markdown"])
                .filter("Text", &["txt"])
                .file_name(name),
            if close_after {
                DialogThen::SaveAsClose
            } else {
                DialogThen::SaveAs
            },
        );
    }

    pub(crate) fn update_title(&mut self, ctx: &egui::Context) {
        let marker = if self.tabs.any_dirty() { " •" } else { "" };
        let name = self.tabs.editor().document().display_name();
        let title = format!("MD View — {name}{marker}");
        if title != self.window_title {
            self.window_title.clone_from(&title);
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        }
    }

    pub(crate) fn handle_close_request(&mut self, ctx: &egui::Context) {
        // ⌘Q and the Dock's Quit (macOS) become an ordinary close, which asks first.
        if mdview_macos::take_quit_request() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if !ctx.input(|input| input.viewport().close_requested()) {
            return;
        }
        if !self.close_guard.is_allowed() {
            let dirty = self.tabs.any_dirty();
            log::info!("close requested dirty={dirty}");
            if self.close_guard.should_prompt(ctx, dirty) {
                log::debug!(
                    "close prompt title={} save={} discard={} cancel={}",
                    self.t("Save changes?"),
                    self.t("Save"),
                    self.t("Discard"),
                    self.t("Cancel")
                );
                self.close_prompt_open = true;
                return;
            }
        }
        if mdview_macos::terminate() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
    }

    pub(crate) fn show_close_prompt(&mut self, ctx: &egui::Context) {
        let title = self.t("Save changes?");
        let message = self.t("Do you want to save your changes before closing?");
        let save = self.t("Save");
        let discard = self.t("Discard");
        let cancel = self.t("Cancel");
        let choice = crisol::show_choice_window(
            ctx,
            &title,
            &message,
            &[&save, &discard, &cancel],
            &mut self.close_prompt_open,
        );
        match choice {
            Some(0) => {
                self.close_prompt_open = false;
                self.continue_close(ctx);
            }
            Some(1) => {
                self.close_prompt_open = false;
                self.close_guard.allow_close(ctx);
            }
            Some(_) => self.close_prompt_open = false,
            None => {}
        }
    }
}
