//! Explorer state and snapshot tests.

use crisol::egui;
use std::path::PathBuf;

use egui_kittest::Harness;
use mdview_i18n::{LanguagePreference, Translations};
use mdview_workspace::Workspace;

use super::*;

#[test]
fn explorer_is_visible_only_with_a_folder() {
    let mut sidebar = Sidebar::new(260.0, false, true);
    assert!(sidebar.should_show(true));
    assert!(!sidebar.should_show(false));
    sidebar.open = false;
    assert!(!sidebar.should_show(true));
    sidebar.reveal();
    assert!(sidebar.should_show(true));
}

#[test]
fn active_workspace_file_expands_its_ancestors() {
    let temp = tempfile::tempdir().expect("temp dir");
    let dir = mdview_workspace::canonical(temp.path()).join("project");
    std::fs::create_dir_all(dir.join("src").join("nested")).expect("src");
    std::fs::write(dir.join("README.md"), "# Read me\n").expect("readme");
    std::fs::write(dir.join("src/nested/file.md"), "# File\n").expect("file");
    let mut workspace = Workspace::open(&dir).expect("workspace");
    let mut sidebar = Sidebar::new(260.0, false, true);
    let file = workspace.root().join("src/nested/file.md");
    let translations = Translations::new();
    let lang = translations.lang(LanguagePreference::English);
    let mut icons = crisol::Icons::new();
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        sidebar.show(
            ui,
            &mut workspace,
            SidebarView {
                translations: &translations,
                lang,
                icons: &mut icons,
                light: true,
                active: Some(&file),
                external: &[],
            },
        );
    });
    output.textures_delta.clear();

    assert!(
        workspace
            .root_entry()
            .find(&workspace.root().join("src"))
            .is_some_and(|entry| entry.expanded),
        "the parent folder was not expanded"
    );
    assert!(
        workspace
            .root_entry()
            .find(&workspace.root().join("src/nested"))
            .is_some_and(|entry| entry.expanded),
        "the nested folder was not expanded"
    );
    assert_eq!(sidebar.tree.selected, Some(SidebarKey::Workspace(file)));
}

fn sidebar_snapshot_with(name: &str, pixels_per_point: f32, with_external: bool) {
    sidebar_snapshot_sized(name, pixels_per_point, with_external, "project", 260.0);
}

fn sidebar_snapshot_sized(name: &str, pixels_per_point: f32, with_external: bool, folder: &str, width: f32) {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = mdview_workspace::canonical(temp.path());
    let dir = root.join(folder);
    std::fs::create_dir(&dir).expect("project");
    std::fs::create_dir(dir.join("src")).expect("src");
    std::fs::create_dir(dir.join("docs")).expect("docs");
    std::fs::write(dir.join("README.md"), "# Read me\n").expect("readme");
    std::fs::write(dir.join("main.rs"), "fn main() {}\n").expect("main");
    std::fs::write(dir.join("src/lib.rs"), "").expect("lib");
    std::fs::write(dir.join("docs/guide.md"), "# Guide\n").expect("guide");
    let mut workspace = Workspace::open(&dir).expect("workspace");
    workspace.expand(&dir.join("src"));
    let mut external = Vec::new();
    if with_external {
        let folder = root.join("external");
        std::fs::create_dir(&folder).expect("external");
        std::fs::write(folder.join("notes.md"), "# Notes\n").expect("notes");
        std::fs::write(folder.join("photo.png"), "").expect("photo");
        external = vec![folder.join("notes.md"), folder.join("photo.png")];
    }
    let active: Option<PathBuf> = with_external.then(|| external[0].clone());
    let mut sidebar = Sidebar::new(width, false, true);
    let mut icons = crisol::Icons::new();
    sidebar.open = true;
    let translations = Translations::new();
    let lang = translations.lang(LanguagePreference::English);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(width, 380.0))
        .with_pixels_per_point(pixels_per_point)
        .build_ui(move |ui| {
            sidebar.show(
                ui,
                &mut workspace,
                SidebarView {
                    translations: &translations,
                    lang,
                    icons: &mut icons,
                    light: true,
                    active: active.as_deref(),
                    external: &external,
                },
            );
        });
    harness.run();
    harness.snapshot(name);
}

#[test]
fn sidebar_snapshot() {
    sidebar_snapshot_with("sidebar", 1.0, false);
}

#[test]
fn sidebar_2x_snapshot() {
    sidebar_snapshot_with("sidebar-2x", 2.0, false);
}

/// A long folder name in a narrow panel truncates instead of running under the buttons.
#[test]
fn sidebar_narrow_snapshot() {
    sidebar_snapshot_sized("sidebar-narrow", 1.0, false, "a-very-long-project-folder-name", 210.0);
}

#[test]
fn sidebar_external_snapshot() {
    sidebar_snapshot_with("sidebar-external", 1.0, true);
}

#[test]
fn keyboard_navigation_works_after_clicking_a_row() {
    use egui_kittest::kittest::Queryable;
    use std::{cell::RefCell, rc::Rc};

    let temp = tempfile::tempdir().expect("temp dir");
    let dir = mdview_workspace::canonical(temp.path()).join("project");
    std::fs::create_dir_all(dir.join("docs")).expect("docs");
    std::fs::write(dir.join("docs/guide.md"), "# Guide\n").expect("guide");
    std::fs::write(dir.join("README.md"), "# Read me\n").expect("readme");
    let mut workspace = Workspace::open(&dir).expect("workspace");
    let mut sidebar = Sidebar::new(260.0, false, true);
    sidebar.open = true;
    let mut icons = crisol::Icons::new();
    let translations = Translations::new();
    let lang = translations.lang(LanguagePreference::English);
    let opened: Rc<RefCell<Vec<PathBuf>>> = Rc::default();
    let selected: Rc<RefCell<Option<SidebarKey>>> = Rc::default();
    let (opened_in, selected_in) = (opened.clone(), selected.clone());
    let mut harness = Harness::builder()
        .with_size(egui::vec2(260.0, 300.0))
        .build_ui(move |ui| {
            let events = sidebar.show(
                ui,
                &mut workspace,
                SidebarView {
                    translations: &translations,
                    lang,
                    icons: &mut icons,
                    light: true,
                    active: None,
                    external: &[],
                },
            );
            for event in events {
                if let SidebarEvent::Open(path) = event {
                    opened_in.borrow_mut().push(path);
                }
            }
            *selected_in.borrow_mut() = sidebar.tree.selected.clone();
        });
    harness.run();
    harness.get_by_role_and_label(egui::Role::TreeItem, "docs").click();
    harness.run();
    assert_eq!(
        selected.borrow().as_ref(),
        Some(&SidebarKey::Workspace(dir.join("docs")))
    );
    harness.key_press(egui::Key::ArrowDown);
    harness.run();
    assert_eq!(
        selected.borrow().as_ref(),
        Some(&SidebarKey::Workspace(dir.join("docs/guide.md"))),
        "Down moves into the expanded folder"
    );
    harness.key_press(egui::Key::Enter);
    harness.run();
    assert_eq!(
        opened.borrow().as_slice(),
        &[dir.join("docs/guide.md")],
        "Enter opens the file"
    );
    harness.key_press(egui::Key::ArrowLeft);
    harness.run();
    assert_eq!(
        selected.borrow().as_ref(),
        Some(&SidebarKey::Workspace(dir.join("docs"))),
        "Left goes to the parent"
    );
}
