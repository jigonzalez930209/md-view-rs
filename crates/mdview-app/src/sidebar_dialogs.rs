//! Create, rename, and delete dialogs for the explorer.

use super::*;
use crisol::egui;

impl Sidebar {
    pub(super) fn dialogs(
        &mut self,
        ctx: &egui::Context,
        workspace: &mut Workspace,
        events: &mut Vec<SidebarEvent>,
        t: &dyn Fn(&str) -> String,
    ) {
        if let Some(mut dialog) = self.creating.take() {
            let title = match dialog.kind {
                CreateKind::File => t("New file"),
                CreateKind::Folder => t("New folder"),
            };
            let label = match dialog.kind {
                CreateKind::File => t("File name"),
                CreateKind::Folder => t("Folder name"),
            };
            let description = format!("{} {}", t("Creating in"), dialog.parent.display());
            let confirm = t("Create");
            let cancel = t("Cancel");
            let error = self.error.take();
            let mut prompt = crisol::NamePrompt {
                title: &title,
                description: &description,
                label: &label,
                value: &mut dialog.name,
                confirm: &confirm,
                cancel: &cancel,
                error: error.as_deref(),
            };
            match crisol::show_name_prompt(ctx, &mut prompt) {
                Some(crisol::PromptAction::Submit) => {
                    let result = match dialog.kind {
                        CreateKind::File => workspace_ops::create_file(&dialog.parent, &dialog.name),
                        CreateKind::Folder => workspace_ops::create_folder(&dialog.parent, &dialog.name),
                    };
                    match result {
                        Ok(path) => {
                            workspace.refresh_dir(&dialog.parent);
                            workspace.expand(&dialog.parent);
                            if path.is_file() {
                                events.push(SidebarEvent::Open(path));
                            }
                        }
                        Err(error) => {
                            self.error = Some(error.to_string());
                            self.creating = Some(dialog);
                        }
                    }
                }
                Some(_) => {}
                None => {
                    self.error = error;
                    self.creating = Some(dialog);
                }
            }
        }

        if let Some((path, mut name)) = self.renaming.take() {
            let title = t("Rename");
            let description = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let label = t("New name");
            let confirm = t("Rename");
            let cancel = t("Cancel");
            let error = self.error.take();
            let mut prompt = crisol::NamePrompt {
                title: &title,
                description: &description,
                label: &label,
                value: &mut name,
                confirm: &confirm,
                cancel: &cancel,
                error: error.as_deref(),
            };
            match crisol::show_name_prompt(ctx, &mut prompt) {
                Some(crisol::PromptAction::Submit) => match workspace_ops::rename(&path, &name) {
                    Ok(to) => {
                        if let Some(parent) = path.parent() {
                            workspace.refresh_dir(parent);
                        }
                        if let Some(parent) = to.parent() {
                            workspace.refresh_dir(parent);
                        }
                        events.push(SidebarEvent::Renamed { from: path, to });
                    }
                    Err(error) => {
                        self.error = Some(error.to_string());
                        self.renaming = Some((path, name));
                    }
                },
                Some(_) => {}
                None => {
                    self.error = error;
                    self.renaming = Some((path, name));
                }
            }
        }

        if let Some(path) = self.deleting.clone() {
            let title = t("Delete");
            let message = format!("{} {}", t("Delete this entry permanently?"), path.display());
            let confirm = t("Delete");
            let cancel = t("Cancel");
            let prompt = crisol::ConfirmPrompt {
                title: &title,
                message: &message,
                confirm: &confirm,
                cancel: &cancel,
                danger: true,
            };
            match crisol::show_confirm_prompt(ctx, &prompt) {
                Some(crisol::PromptAction::Submit) => match workspace_ops::delete(&path) {
                    Ok(()) => {
                        if let Some(parent) = path.parent() {
                            workspace.refresh_dir(parent);
                        }
                        events.push(SidebarEvent::Deleted(path));
                        self.deleting = None;
                    }
                    Err(error) => self.error = Some(error.to_string()),
                },
                Some(_) => self.deleting = None,
                None => {}
            }
        }
    }
}
