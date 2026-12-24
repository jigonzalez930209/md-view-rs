//! Native dialog answers.

use crisol::dialogs::{Answer, FileDialog, MessageResult};
use crisol::egui;

use crate::app::{DialogThen, MdViewApp};

impl MdViewApp {
    /// Ask for files to open. There is no type filter: the application opens any text file
    /// and many media types, and a filter hid the ones it did not list.
    pub(crate) fn ask_open(&mut self) {
        self.dialogs
            .ask(FileDialog::open_many().title(self.t("Open file")), DialogThen::Open);
    }

    pub(crate) fn ask_open_folder(&mut self) {
        self.dialogs.ask(
            FileDialog::folder().title(self.t("Open folder")),
            DialogThen::OpenFolder,
        );
    }

    /// Ask where to save the active tab.
    pub(crate) fn ask_save_as(&mut self, then: DialogThen) {
        let named = self.tabs.editor().document().path().is_some();
        let name = if named {
            self.tabs.editor().document().display_name()
        } else {
            "untitled.md".to_owned()
        };
        let mut dialog = FileDialog::save().title(self.t("Save file")).file_name(name);
        // Other file types keep their own extension instead of being offered Markdown's.
        if self.tabs.active().is_markdown() {
            dialog = dialog
                .filter("Markdown", &["md", "markdown"])
                .filter(self.t("Text"), &["txt"]);
        }
        self.dialogs.ask(dialog, then);
    }

    pub(crate) fn handle_dialog_answers(&mut self, ctx: &egui::Context) {
        for (then, answer) in self.dialogs.take_answers() {
            match (then, answer) {
                (DialogThen::Open, Answer::Paths(paths)) => {
                    for path in paths {
                        if let Err(error) = self.open_path(&path) {
                            self.show_error(format!("{} {error}", self.t("Could not open file.")));
                        }
                    }
                    self.update_title(ctx);
                }
                (DialogThen::OpenFolder, Answer::Paths(paths)) => {
                    if let Some(path) = paths.first() {
                        self.open_workspace(path, ctx);
                    }
                }
                (DialogThen::SaveAs, Answer::Paths(paths)) => {
                    if let Some(path) = paths.first() {
                        self.save_to(path, false, Some(ctx));
                    }
                }
                (DialogThen::SaveAsClose, Answer::Paths(paths)) => {
                    if let Some(path) = paths.first() {
                        self.save_to(path, true, Some(ctx));
                    }
                }
                (DialogThen::SaveAsCloseTab(identity), Answer::Paths(paths)) => {
                    if let Some(path) = paths.first()
                        && let Some(index) = self.tabs.find_identity(identity)
                    {
                        self.tabs.set_active(index);
                        self.save_to(path, false, Some(ctx));
                        self.close_if_saved(identity, ctx);
                    }
                }
                (DialogThen::ReloadConflict(index), Answer::Message(MessageResult::Yes)) => {
                    self.apply_conflict(index, crate::conflict::ConflictAction::Reload, ctx);
                }
                (DialogThen::KeepMineConflict(index), Answer::Message(MessageResult::Yes)) => {
                    self.apply_conflict(index, crate::conflict::ConflictAction::KeepMine, ctx);
                }
                (_, Answer::Unavailable(reason)) => {
                    self.show_error(reason);
                }
                _ => {}
            }
        }
    }
}
