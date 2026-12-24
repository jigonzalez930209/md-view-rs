//! Closing tabs and the window without losing work.

use crisol::egui;

use crate::app::{DialogThen, MdViewApp};

/// How many closed tabs Reopen Closed Tab remembers.
const CLOSED_TABS: usize = 20;

impl MdViewApp {
    /// Close a tab. A tab with unsaved changes asks first: save, discard, or cancel.
    pub(crate) fn close_tab(&mut self, index: usize, ctx: &egui::Context) {
        let Some(tab) = self.tabs.tabs().get(index) else {
            return;
        };
        if tab.editor.document().is_dirty() {
            let identity = tab.editor.identity();
            // Show the document the question is about.
            self.tabs.set_active(index);
            self.update_title(ctx);
            self.closing_tab = Some(identity);
            ctx.request_repaint();
            return;
        }
        self.remove_tab(index);
        self.media.clear_cache();
        self.sync_session();
        self.update_title(ctx);
    }

    /// Remove a tab without asking and remember its file for Reopen Closed Tab.
    pub(crate) fn remove_tab(&mut self, index: usize) {
        if let Some(tab) = self.tabs.tabs().get(index)
            && let Some(path) = tab.editor.document().path()
        {
            let closed = (path.to_path_buf(), tab.mode);
            self.closed_tabs.retain(|(path, _)| *path != closed.0);
            self.closed_tabs.push(closed);
            if self.closed_tabs.len() > CLOSED_TABS {
                self.closed_tabs.remove(0);
            }
        }
        self.tabs.close(index);
    }

    /// Close the tab once its changes are on disk; a failed save keeps it open.
    pub(crate) fn close_if_saved(&mut self, identity: u64, ctx: &egui::Context) {
        if let Some(index) = self.tabs.find_identity(identity)
            && !self.tabs.tabs()[index].editor.document().is_dirty()
        {
            self.close_tab(index, ctx);
        }
    }

    /// Open the most recently closed file that still exists and is not open.
    pub(crate) fn reopen_closed_tab(&mut self, ctx: &egui::Context) {
        while let Some((path, mode)) = self.closed_tabs.pop() {
            if !path.is_file() || self.tabs.find_path(&path).is_some() {
                continue;
            }
            if let Err(error) = self.open_path(&path) {
                self.show_error(format!("{} {error}", self.t("Could not open file.")));
            } else if let Some(index) = self.tabs.find_path(&path) {
                self.tabs.set_mode(index, mode);
                self.sync_session();
            }
            self.update_title(ctx);
            return;
        }
    }

    /// The prompt for closing one unsaved tab.
    pub(crate) fn show_tab_close_prompt(&mut self, ctx: &egui::Context) {
        let Some(identity) = self.closing_tab else {
            return;
        };
        let Some(index) = self.tabs.find_identity(identity) else {
            self.closing_tab = None;
            return;
        };
        let name = self.document_name(&self.tabs.tabs()[index]);
        let message = format!("{}\n{name}", self.t("This document has unsaved changes."));
        let mut open = true;
        let choice = self.save_choice(ctx, &message, &mut open);
        if choice.is_none() && open {
            return;
        }
        self.closing_tab = None;
        match choice {
            Some(0) => {
                self.tabs.set_active(index);
                let path = self.active_document_path();
                if let Some(path) = path {
                    self.save_to(&path, false, Some(ctx));
                    self.close_if_saved(identity, ctx);
                } else {
                    self.ask_save_as(DialogThen::SaveAsCloseTab(identity));
                }
            }
            Some(1) => {
                self.remove_tab(index);
                self.media.clear_cache();
                self.sync_session();
                self.update_title(ctx);
            }
            _ => self.tabs.focus_active_editor(),
        }
    }

    /// The prompt for closing the window with unsaved tabs.
    pub(crate) fn show_close_prompt(&mut self, ctx: &egui::Context) {
        let message = self.t("Do you want to save your changes before closing?");
        let mut open = self.close_prompt_open;
        let choice = self.save_choice(ctx, &message, &mut open);
        self.close_prompt_open = open && choice.is_none();
        match choice {
            Some(0) => self.continue_close(ctx),
            Some(1) => self.close_guard.allow_close(ctx),
            _ => {}
        }
    }

    /// Save (0), discard (1), or cancel (2).
    fn save_choice(&self, ctx: &egui::Context, message: &str, open: &mut bool) -> Option<usize> {
        let buttons = [self.t("Save"), self.t("Discard"), self.t("Cancel")];
        let choice = crisol::show_choice_window(
            ctx,
            &self.t("Save changes?"),
            message,
            &[&buttons[0], &buttons[1], &buttons[2]],
            open,
        );
        // Enter is the primary action, unless Tab moved the focus to a button.
        let enter =
            ctx.memory(|memory| memory.focused().is_none()) && ctx.input(|input| input.key_pressed(egui::Key::Enter));
        choice.or(enter.then_some(0))
    }
}
