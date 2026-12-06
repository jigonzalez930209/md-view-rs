//! The workspace explorer.
//!
//! Crisol owns the tree widget, keyboard navigation, selection, and Material icons. The
//! application keeps the workspace model, create/rename/delete flows, and the open-file
//! events that the rest of MD View consumes.

use crisol::egui;
use std::path::{Path, PathBuf};

use mdview_i18n::Translations;
use mdview_workspace::Workspace;

use crisol::components::{IconButton, IconComponent as _};

use crate::workspace_ops;

#[path = "sidebar_dialogs.rs"]
mod sidebar_dialogs;

/// Something the application must react to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SidebarEvent {
    /// Open a file in a tab.
    Open(PathBuf),
    /// A path opened from the tree should get focus.
    Renamed { from: PathBuf, to: PathBuf },
    /// A path was deleted.
    Deleted(PathBuf),
    /// Close the tabs of these files (the External folder's "Close all").
    CloseAll(Vec<PathBuf>),
}

pub(super) enum CreateKind {
    File,
    Folder,
}

pub(super) struct CreateDialog {
    pub(super) kind: CreateKind,
    pub(super) parent: PathBuf,
    pub(super) name: String,
}

/// Everything the explorer needs for one frame.
pub struct SidebarView<'a> {
    /// Translator.
    pub translations: &'a Translations,
    /// Active language.
    pub lang: craft_i18n::Lang,
    /// Icon cache.
    pub icons: &'a mut crisol::Icons,
    /// Whether the light theme is active.
    pub light: bool,
    /// Path of the file in the active tab.
    pub active: Option<&'a Path>,
    /// Open files outside the workspace, already sorted for display.
    pub external: &'a [PathBuf],
}

/// Stable key of one explorer row.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum SidebarKey {
    Workspace(PathBuf),
    External(PathBuf),
    ExternalRoot,
}

/// Persistent explorer state.
pub struct Sidebar {
    /// Whether the panel is visible.
    pub open: bool,
    pub width: f32,
    pub show_hidden: bool,
    pub respect_gitignore: bool,
    pub(super) tree: crisol::TreeState<SidebarKey>,
    pub(super) last_active: Option<PathBuf>,
    pub(super) renaming: Option<(PathBuf, String)>,
    pub(super) creating: Option<CreateDialog>,
    pub(super) deleting: Option<PathBuf>,
    pub(super) error: Option<String>,
}

impl Sidebar {
    /// Build the explorer with persisted display options.
    pub fn new(width: f32, show_hidden: bool, respect_gitignore: bool) -> Self {
        Self {
            open: true,
            width,
            show_hidden,
            respect_gitignore,
            tree: crisol::TreeState::default(),
            last_active: None,
            renaming: None,
            creating: None,
            deleting: None,
            error: None,
        }
    }

    /// Whether the explorer should occupy screen space.
    pub fn should_show(&self, workspace_open: bool) -> bool {
        workspace_open && self.open
    }

    /// Force the explorer visible after a folder opens.
    pub fn reveal(&mut self) {
        self.open = true;
    }

    /// Clear the active row so the next frame re-syncs it after a workspace refresh.
    pub(super) fn reset_active(&mut self) {
        self.last_active = None;
        self.tree = crisol::TreeState::default();
    }

    /// Start renaming a path from a command or shortcut.
    pub fn begin_rename(&mut self, path: PathBuf) {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.renaming = Some((path, name));
    }

    /// Start deleting a path from a command or shortcut.
    pub fn begin_delete(&mut self, path: PathBuf) {
        self.deleting = Some(path);
    }

    /// Start the new-file prompt in a workspace folder.
    pub(crate) fn begin_new_file(&mut self, parent: PathBuf) {
        self.creating = Some(CreateDialog {
            kind: CreateKind::File,
            parent,
            name: "untitled.md".to_owned(),
        });
    }

    /// Draw the explorer and return the application-level events.
    pub fn show(&mut self, ui: &mut egui::Ui, workspace: &mut Workspace, view: SidebarView<'_>) -> Vec<SidebarEvent> {
        let SidebarView {
            translations,
            lang,
            icons,
            light,
            active,
            external,
        } = view;
        let t = |source: &str| translations.t(lang, source);
        let mut events = Vec::new();
        let mut actions = Vec::new();

        // Reveal the active document once per activation, matching the old explorer.
        if self.last_active.as_deref() != active {
            self.last_active = active.map(Path::to_path_buf);
            if let Some(path) = active {
                expand_to_path(workspace, path);
            }
        }

        let root_name = workspace.root_entry().name.to_uppercase();
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            // Buttons claim their space first; the folder name gets what is left and truncates
            // with an ellipsis (full name on hover) instead of running under the buttons.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(4.0);
                if IconButton::new("collapse", &t("Collapse folders"))
                    .show(ui, icons)
                    .clicked()
                {
                    actions.push(Action::CollapseAll);
                }
                if IconButton::new("refresh", &t("Refresh")).show(ui, icons).clicked() {
                    actions.push(Action::RefreshRoot);
                }
                if IconButton::new("folder-plus", &t("New folder"))
                    .show(ui, icons)
                    .clicked()
                {
                    self.creating = Some(CreateDialog {
                        kind: CreateKind::Folder,
                        parent: workspace.root().to_path_buf(),
                        name: "folder".to_owned(),
                    });
                }
                if IconButton::new("file-plus", &t("New file")).show(ui, icons).clicked() {
                    self.creating = Some(CreateDialog {
                        kind: CreateKind::File,
                        parent: workspace.root().to_path_buf(),
                        name: "untitled.md".to_owned(),
                    });
                }
                ui.add_space(4.0);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&root_name)
                                .size(11.5)
                                .strong()
                                .color(ui.visuals().weak_text_color()),
                        )
                        .truncate(),
                    )
                    .on_hover_text(workspace.root().display().to_string());
                });
            });
        });
        ui.add_space(4.0);

        if let Some(error) = &self.error {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(6.0);
                ui.colored_label(ui.visuals().error_fg_color, error);
            });
            ui.add_space(2.0);
        }

        let nodes = build_nodes(workspace, external);
        let active_key = active.map(|path| {
            if path.starts_with(workspace.root()) {
                SidebarKey::Workspace(path.to_path_buf())
            } else {
                SidebarKey::External(path.to_path_buf())
            }
        });
        let tree_view = crisol::TreeView {
            id_salt: "mdview_explorer",
            active: active_key.as_ref(),
            light,
        };
        let tree_events = crisol::show_tree(ui, icons, &nodes, &mut self.tree, &tree_view, |ui, icons, node| {
            context_menu(ui, icons, node, &mut actions, &t);
        });
        for event in tree_events {
            match event {
                crisol::TreeEvent::Toggle(SidebarKey::Workspace(path)) => {
                    let before = workspace
                        .root_entry()
                        .find(&path)
                        .map(|entry| entry.expanded)
                        .unwrap_or(false);
                    workspace.toggle(&path);
                    let after = workspace
                        .root_entry()
                        .find(&path)
                        .map(|entry| entry.expanded)
                        .unwrap_or(false);
                    log::debug!("explorer toggle path={} before={before} after={after}", path.display());
                }
                crisol::TreeEvent::Open(key) => {
                    if let Some(path) = key.path() {
                        events.push(SidebarEvent::Open(path.to_path_buf()));
                    }
                }
                crisol::TreeEvent::Rename(key) => {
                    if let Some(path) = key.path() {
                        self.begin_rename(path.to_path_buf());
                    }
                }
                _ => {}
            }
        }
        if !actions.is_empty() {
            ui.ctx().request_repaint();
        }
        for action in actions {
            match action {
                Action::Open(path) => events.push(SidebarEvent::Open(path)),
                Action::NewFile(parent) => {
                    self.creating = Some(CreateDialog {
                        kind: CreateKind::File,
                        parent,
                        name: "untitled.md".to_owned(),
                    });
                }
                Action::NewFolder(parent) => {
                    self.creating = Some(CreateDialog {
                        kind: CreateKind::Folder,
                        parent,
                        name: "folder".to_owned(),
                    });
                }
                Action::Rename(path) => self.begin_rename(path),
                Action::Delete(path) => self.deleting = Some(path),
                Action::Reveal(path) => {
                    if let Err(error) = workspace_ops::reveal(&path) {
                        self.error = Some(error.to_string());
                    }
                }
                Action::CloseAll(paths) => events.push(SidebarEvent::CloseAll(paths)),
                Action::RefreshRoot => {
                    let root = workspace.root().to_path_buf();
                    workspace.refresh_dir(&root);
                }
                Action::CollapseAll => {
                    let children = workspace.root_entry().children.clone().unwrap_or_default();
                    for child in children.iter().filter(|entry| entry.is_dir) {
                        workspace.collapse(&child.path);
                    }
                }
            }
        }

        self.dialogs(ui.ctx(), workspace, &mut events, &t);
        events
    }
}

enum Action {
    Open(PathBuf),
    NewFile(PathBuf),
    NewFolder(PathBuf),
    Rename(PathBuf),
    Delete(PathBuf),
    Reveal(PathBuf),
    CloseAll(Vec<PathBuf>),
    RefreshRoot,
    CollapseAll,
}

impl SidebarKey {
    fn path(&self) -> Option<&Path> {
        match self {
            Self::Workspace(path) | Self::External(path) => Some(path),
            Self::ExternalRoot => None,
        }
    }
}

fn build_nodes(workspace: &Workspace, external: &[PathBuf]) -> Vec<crisol::TreeNode<SidebarKey>> {
    let mut nodes = workspace
        .root_entry()
        .children
        .as_deref()
        .unwrap_or_default()
        .iter()
        .map(entry_node)
        .collect::<Vec<_>>();
    if !external.is_empty() {
        let children = external
            .iter()
            .map(|path| {
                crisol::TreeNode::leaf(
                    SidebarKey::External(path.clone()),
                    path.file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.display().to_string()),
                    crisol::RowIcon::MaterialFile(path.clone()),
                )
                .tap_tooltip(path.display().to_string())
            })
            .collect();
        nodes.push(
            crisol::TreeNode::folder(
                SidebarKey::ExternalRoot,
                "External",
                crisol::RowIcon::Glyph("files".to_owned()),
                true,
                children,
            )
            .tap_tooltip("Files outside the workspace"),
        );
    }
    nodes
}

trait TreeNodeTooltip {
    fn tap_tooltip(self, tooltip: impl Into<String>) -> Self;
}

impl TreeNodeTooltip for crisol::TreeNode<SidebarKey> {
    fn tap_tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
}

fn entry_node(entry: &mdview_workspace::Entry) -> crisol::TreeNode<SidebarKey> {
    let icon = if entry.is_dir {
        crisol::RowIcon::MaterialFolder(entry.name.clone())
    } else {
        crisol::RowIcon::MaterialFile(entry.path.clone())
    };
    let mut node = if entry.is_dir {
        let children = entry
            .children
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(entry_node)
            .collect();
        crisol::TreeNode::folder(
            SidebarKey::Workspace(entry.path.clone()),
            entry.name.clone(),
            icon,
            entry.expanded,
            children,
        )
    } else {
        crisol::TreeNode::leaf(SidebarKey::Workspace(entry.path.clone()), entry.name.clone(), icon)
    };
    node.tooltip = Some(entry.path.display().to_string());
    node
}

fn context_menu(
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

/// Expand every workspace ancestor of `path` so the active row can be revealed.
fn expand_to_path(workspace: &mut Workspace, path: &Path) {
    let root = workspace.root().to_path_buf();
    if !path.starts_with(&root) {
        return;
    }
    let mut directories = Vec::new();
    let mut current = path.parent();
    while let Some(directory) = current {
        if !directory.starts_with(&root) {
            break;
        }
        directories.push(directory.to_path_buf());
        if directory == root {
            break;
        }
        current = directory.parent();
    }
    for directory in directories.into_iter().rev() {
        if directory != root {
            workspace.expand(&directory);
        }
    }
}

#[cfg(test)]
#[path = "sidebar_tests.rs"]
mod tests;
