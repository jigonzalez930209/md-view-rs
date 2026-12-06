//! Update dialog and polling.

use crate::app::MdViewApp;
use crate::install::{InstallKind, current_plan, spawn_restart};
use crate::updater::{AutoUpdate, UpdateEvent, UpdateState, select_asset, start_check, start_download, start_install};
use crisol::egui;

impl MdViewApp {
    /// Check the configured manifest without blocking the UI.
    pub(crate) fn check_for_updates(&mut self) {
        if !self.prefs.get().updates.enabled {
            self.update = Some(UpdateState::Info("Update checking is disabled in settings.".to_owned()));
            return;
        }
        let url = self.manifest_url();
        self.update = Some(UpdateState::Checking(start_check(
            url,
            env!("CARGO_PKG_VERSION").to_owned(),
        )));
    }

    /// Poll update workers and repaint when the state changes.
    pub(crate) fn poll_updates(&mut self, ctx: &egui::Context) {
        self.poll_auto_update(ctx);
        let mut next = None;
        match &self.update {
            Some(UpdateState::Checking(receiver)) => {
                if let Ok(event) = receiver.try_recv() {
                    next = Some(match event {
                        UpdateEvent::Available(manifest) => UpdateState::Available {
                            manifest,
                            manifest_url: self.manifest_url(),
                            downloading: None,
                        },
                        UpdateEvent::UpToDate => UpdateState::Info("You are running the latest version.".to_owned()),
                        UpdateEvent::Failed(error) => UpdateState::Failed(error),
                        UpdateEvent::Downloaded(_) | UpdateEvent::Installed(_) => {
                            UpdateState::Failed("Unexpected update event.".to_owned())
                        }
                    });
                }
            }
            Some(UpdateState::Available {
                manifest,
                manifest_url,
                downloading: Some(receiver),
            }) => {
                if let Ok(event) = receiver.try_recv() {
                    next = Some(match event {
                        UpdateEvent::Downloaded(path) => UpdateState::Downloaded { path, installing: None },
                        UpdateEvent::Installed(outcome) => UpdateState::Installed {
                            restart: outcome.restart,
                            message: outcome.message,
                        },
                        UpdateEvent::Failed(error) => UpdateState::Failed(error),
                        UpdateEvent::Available(_) | UpdateEvent::UpToDate => UpdateState::Available {
                            manifest: manifest.clone(),
                            manifest_url: manifest_url.clone(),
                            downloading: None,
                        },
                    });
                }
            }
            Some(UpdateState::Downloaded {
                path,
                installing: Some(receiver),
            }) => {
                if let Ok(event) = receiver.try_recv() {
                    next = Some(match event {
                        UpdateEvent::Installed(outcome) => UpdateState::Installed {
                            restart: outcome.restart,
                            message: outcome.message,
                        },
                        UpdateEvent::Failed(error) => UpdateState::Failed(error),
                        _ => UpdateState::Downloaded {
                            path: path.clone(),
                            installing: None,
                        },
                    });
                }
            }
            _ => {}
        }
        if let Some(next) = next {
            self.update = Some(next);
            ctx.request_repaint();
        } else if matches!(
            self.update,
            Some(
                UpdateState::Checking(_)
                    | UpdateState::Available {
                        downloading: Some(_),
                        ..
                    }
                    | UpdateState::Downloaded {
                        installing: Some(_),
                        ..
                    }
            )
        ) {
            // The update worker has no handle on the UI; look again shortly while it runs.
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    /// The update channel: `MDVIEW_UPDATE_MANIFEST`, then `[updates] manifest_url`, then the
    /// GitHub releases of the project (also when an older config saved an empty URL).
    fn manifest_url(&self) -> String {
        std::env::var("MDVIEW_UPDATE_MANIFEST")
            .ok()
            .filter(|url| !url.trim().is_empty())
            .or_else(|| Some(self.prefs.get().updates.manifest_url.clone()).filter(|url| !url.trim().is_empty()))
            .unwrap_or_else(|| crate::updater::DEFAULT_MANIFEST_URL.to_owned())
    }

    /// On launch, when both update switches are on: check once and, if a newer release fits
    /// this platform, download and verify it without interrupting. Nothing runs after that,
    /// and nothing runs at all when the user turned the switch off.
    pub(crate) fn start_auto_update(&mut self) {
        let updates = &self.prefs.get().updates;
        if !updates.enabled || !updates.auto {
            log::info!("automatic update check skipped: disabled in settings");
            return;
        }
        self.auto_update = Some(AutoUpdate::Checking(start_check(
            self.manifest_url(),
            env!("CARGO_PKG_VERSION").to_owned(),
        )));
    }

    /// Advance the background check/download; once verified, offer the install dialog.
    fn poll_auto_update(&mut self, ctx: &egui::Context) {
        let next = match &self.auto_update {
            Some(AutoUpdate::Checking(receiver)) => match receiver.try_recv() {
                Ok(UpdateEvent::Available(manifest)) => match select_asset(&manifest) {
                    Some(asset) => {
                        log::info!("automatic update: downloading {} {}", manifest.version, asset.name);
                        Some(Some(AutoUpdate::Downloading(start_download(
                            self.manifest_url(),
                            asset.clone(),
                        ))))
                    }
                    None => Some(None),
                },
                Ok(UpdateEvent::Failed(error)) => {
                    log::warn!("automatic update check failed: {error}");
                    Some(None)
                }
                Ok(_) => Some(None),
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(None),
            },
            Some(AutoUpdate::Downloading(receiver)) => match receiver.try_recv() {
                Ok(UpdateEvent::Downloaded(path)) => {
                    // Show it only when no other update dialog is open; the user installs it.
                    if self.update.is_none() {
                        self.update = Some(UpdateState::Downloaded { path, installing: None });
                        ctx.request_repaint();
                    }
                    Some(None)
                }
                Ok(UpdateEvent::Failed(error)) => {
                    log::warn!("automatic update download failed: {error}");
                    Some(None)
                }
                Ok(_) => Some(None),
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(None),
            },
            None => return,
        };
        match next {
            Some(state) => self.auto_update = state,
            None => ctx.request_repaint_after(std::time::Duration::from_millis(500)),
        }
    }

    /// Show the update dialog and handle its actions.
    pub(crate) fn show_update_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut state) = self.update.take() else {
            return;
        };
        let mut open = true;
        let mut download = None;
        let mut install_path = None;
        let mut restart = false;
        let mut open_folder = None;
        let mut warning = None;
        let title = self.t("Software update");
        crisol::components::Dialog::new("mdview_update", &title, &mut open)
            .width(480.0)
            .show(ctx, |ui| match &mut state {
                UpdateState::Checking(_) => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(self.t("Checking for updates…"));
                    });
                }
                UpdateState::Available {
                    manifest,
                    manifest_url,
                    downloading,
                } => {
                    ui.label(
                        egui::RichText::new(format!("MD View {}", manifest.version))
                            .strong()
                            .color(ui.visuals().text_color()),
                    );
                    if !manifest.notes.is_empty() {
                        ui.label(&manifest.notes);
                    }
                    if downloading.is_some() {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(self.t("Downloading update…"));
                        });
                    } else if let Some(asset) = select_asset(manifest) {
                        ui.label(format!("{} ({})", asset.name, asset.size));
                        if crisol::primary_button(ui, &self.t("Download"), false).clicked() {
                            download = Some((manifest_url.clone(), asset.clone()));
                        }
                    } else {
                        ui.label(self.t("The release has no asset for this platform."));
                    }
                }
                UpdateState::Downloaded { path, installing } => {
                    ui.label(self.t("The update was downloaded and its checksum verified."));
                    ui.label(egui::RichText::new(path.display().to_string()).monospace().small());
                    let plan = current_plan(path);
                    if installing.is_some() {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(self.t("Installing update…"));
                        });
                    } else {
                        ui.label(plan.description);
                        if plan.kind != InstallKind::Unsupported
                            && crisol::primary_button(ui, &self.t("Install update"), false).clicked()
                        {
                            if self.tabs.any_dirty() {
                                warning = Some(self.t("Save or discard your changes before installing an update."));
                            } else {
                                install_path = Some(path.clone());
                            }
                        }
                        if crisol::secondary_button(ui, &self.t("Open downloads folder")).clicked() {
                            open_folder = Some(path.clone());
                        }
                        if plan.kind == InstallKind::Unsupported {
                            ui.label(self.t("Install it with your package manager or the platform installer."));
                        }
                    }
                }
                UpdateState::Installed {
                    restart: needs_restart,
                    message,
                } => {
                    ui.label(message.as_str());
                    if *needs_restart && crisol::primary_button(ui, &self.t("Restart now"), false).clicked() {
                        restart = true;
                    }
                }
                UpdateState::Info(message) => {
                    ui.label(message.as_str());
                }
                UpdateState::Failed(error) => {
                    ui.label(egui::RichText::new(error.as_str()).color(ui.visuals().error_fg_color));
                }
            });
        if let Some(message) = warning {
            state = UpdateState::Failed(message);
        }
        if let Some((manifest_url, asset)) = download
            && let UpdateState::Available { downloading, .. } = &mut state
        {
            *downloading = Some(start_download(manifest_url, asset));
        }
        if let Some(path) = install_path
            && let UpdateState::Downloaded { installing, .. } = &mut state
        {
            *installing = Some(start_install(path));
        }
        if let Some(path) = open_folder
            && let Some(parent) = path.parent()
            && let Err(error) = open::that(parent)
        {
            log::warn!("could not open downloads folder: {error}");
        }
        if restart {
            match spawn_restart() {
                Ok(()) => {
                    self.allow_close = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                Err(error) => {
                    state = UpdateState::Failed(error);
                    open = true;
                }
            }
        }
        if open {
            self.update = Some(state);
        }
    }
}
