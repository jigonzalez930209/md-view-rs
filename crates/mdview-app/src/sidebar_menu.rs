//! The explorer's right-click menu.

use crisol::egui;
use std::path::Path;

use super::{Action, SidebarKey};

pub(super) fn context_menu(
    ui: &mut egui::Ui,
    icons: &mut crisol::Icons,
    node: &crisol::TreeNode<SidebarKey>,
    actions: &mut Vec<Action>,
    t: &dyn Fn(&str) -> String,
) {
    if let Some(path) = node.key.path() {
        log::debug!("explorer context menu path={}", path.display());
    }
    match &node.key {
        SidebarKey::ExternalRoot => {
            if crate::crisol_menu::menu_item(ui, icons, "close", &t("Close all"), None, false) {
                let paths = node
                    .children
                    .iter()
                    .flatten()
                    .filter_map(|child| child.key.path())
                    .map(Path::to_path_buf);
                actions.push(Action::CloseAll(paths.collect()));
                ui.close();
            }
        }
        SidebarKey::External(path) => {
            if crate::crisol_menu::menu_item(ui, icons, "eye", &t("Open"), Some("Enter"), false) {
                actions.push(Action::Open(path.clone()));
                ui.close();
            }
            if crate::crisol_menu::menu_item(ui, icons, "folder-open", &t("Reveal"), None, false) {
                actions.push(Action::Reveal(path.clone()));
                ui.close();
            }
            if crate::crisol_menu::menu_item(ui, icons, "edit", &t("Rename…"), Some("F2"), false) {
                actions.push(Action::Rename(path.clone()));
                ui.close();
            }
        }
        SidebarKey::Workspace(path) if node.is_folder() => {
            if crate::crisol_menu::menu_item(ui, icons, "file-plus", &t("New file"), None, false) {
                actions.push(Action::NewFile(path.clone()));
                ui.close();
            }
            if crate::crisol_menu::menu_item(ui, icons, "folder-plus", &t("New folder"), None, false) {
                actions.push(Action::NewFolder(path.clone()));
                ui.close();
            }
            if crate::crisol_menu::menu_item(ui, icons, "folder-open", &t("Reveal"), None, false) {
                actions.push(Action::Reveal(path.clone()));
                ui.close();
            }
            ui.separator();
            if crate::crisol_menu::menu_item(ui, icons, "edit", &t("Rename…"), Some("F2"), false) {
                actions.push(Action::Rename(path.clone()));
                ui.close();
            }
            if crate::crisol_menu::menu_item(ui, icons, "close", &t("Delete…"), None, true) {
                actions.push(Action::Delete(path.clone()));
                ui.close();
            }
        }
        SidebarKey::Workspace(path) => {
            if crate::crisol_menu::menu_item(ui, icons, "eye", &t("Open"), Some("Enter"), false) {
                actions.push(Action::Open(path.clone()));
                ui.close();
            }
            if crate::crisol_menu::menu_item(ui, icons, "folder-open", &t("Reveal"), None, false) {
                actions.push(Action::Reveal(path.clone()));
                ui.close();
            }
            ui.separator();
            if crate::crisol_menu::menu_item(ui, icons, "edit", &t("Rename…"), Some("F2"), false) {
                actions.push(Action::Rename(path.clone()));
                ui.close();
            }
            if crate::crisol_menu::menu_item(ui, icons, "close", &t("Delete…"), None, true) {
                actions.push(Action::Delete(path.clone()));
                ui.close();
            }
        }
    }
}
