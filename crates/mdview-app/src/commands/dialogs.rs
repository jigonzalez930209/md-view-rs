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

    /// Ask where to export the active Markdown document as PDF.
    pub(crate) fn ask_export_pdf(&mut self) {
        let stem = self
            .tabs
            .editor()
            .document()
            .path()
            .and_then(|path| path.file_stem())
            .and_then(|stem| stem.to_str())
            .unwrap_or("document");
        let dialog = FileDialog::save()
            .title(self.t("Export as PDF…"))
            .file_name(format!("{stem}.pdf"))
            .filter("PDF", &["pdf"]);
        self.dialogs.ask(dialog, DialogThen::ExportPdf);
    }

    /// Render the active Markdown document to a temporary PDF and open it in the system viewer.
    pub(crate) fn print_active_markdown(&mut self) {
        let source = self.tabs.editor().document().snapshot();
        let base_dir = self
            .tabs
            .editor()
            .document()
            .path()
            .and_then(std::path::Path::parent)
            .map(std::path::Path::to_path_buf);
        let stem = self
            .tabs
            .editor()
            .document()
            .path()
            .and_then(|path| path.file_stem())
            .and_then(|stem| stem.to_str())
            .unwrap_or("mdview-print");
        let bytes = crate::pdf_export::render_markdown_pdf(&source, base_dir.as_deref());
        let target = std::env::temp_dir().join(format!("{stem}.pdf"));
        if let Err(error) = std::fs::write(&target, bytes) {
            self.show_error(format!("{} {error}", self.t("Could not write PDF.")));
            return;
        }
        if let Err(error) = open::that(&target) {
            self.show_error(format!("{} {error}", self.t("Could not open PDF for printing.")));
        }
    }

    fn export_active_pdf_to(&mut self, path: &std::path::Path) {
        let source = self.tabs.editor().document().snapshot();
        let base_dir = self
            .tabs
            .editor()
            .document()
            .path()
            .and_then(std::path::Path::parent)
            .map(std::path::Path::to_path_buf);
        let bytes = crate::pdf_export::render_markdown_pdf(&source, base_dir.as_deref());
        if let Err(error) = crisol::core::storage::write_document(path, &bytes) {
            self.show_error(format!("{} {error}", self.t("Could not write PDF.")));
        }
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
                (DialogThen::ExportPdf, Answer::Paths(paths)) => {
                    if let Some(path) = paths.first() {
                        self.export_active_pdf_to(path);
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
