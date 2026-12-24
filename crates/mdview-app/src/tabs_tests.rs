//! Tab presentation and session tests.

use crisol::egui;
use std::path::PathBuf;

use egui_kittest::Harness;
use mdview_model::{Document, Encoding, Eol};

use super::*;

fn document(path: &str) -> Document {
    Document::from_loaded(
        PathBuf::from(path),
        "hello\n".to_owned(),
        Eol::Lf,
        Encoding::Utf8,
        false,
    )
}

const NO_WRAP: Wrap = Wrap {
    markdown: false,
    code: false,
};

#[test]
fn markdown_and_code_wrap_independently() {
    let wrap = Wrap {
        markdown: true,
        code: false,
    };
    let mut tabs = TabSet::new(true, wrap, true);
    let mut open = |path: &str| {
        let text = "text".to_owned();
        tabs.open(
            Document::from_loaded(PathBuf::from(path), text, Eol::Lf, Encoding::Utf8, false),
            None,
        )
    };
    let note = open("/tmp/wrap/note.md");
    let code = open("/tmp/wrap/code.rs");
    assert!(tabs.tabs()[note].editor.status().wrap);
    assert!(!tabs.tabs()[code].editor.status().wrap);
}

#[test]
fn image_documents_open_in_the_viewer_and_never_edit() {
    let mut tab = DocumentTab::new(document("/tmp/photo.png"), None);
    assert!(tab.is_viewer());
    assert_eq!(tab.mode, ViewMode::View);
    tab.set_mode(ViewMode::Edit);
    assert_eq!(tab.mode, ViewMode::View);
    tab.set_mode(ViewMode::Split);
    assert_eq!(tab.mode, ViewMode::View);
}

#[test]
fn opening_the_same_path_reuses_the_tab() {
    let mut tabs = TabSet::new(true, NO_WRAP, true);
    let first = tabs.open(document("/tmp/a.md"), None);
    tabs.new_untitled();
    let again = tabs.open(document("/tmp/a.md"), None);
    assert_eq!(first, again);
    assert_eq!(tabs.len(), 2);
    assert_eq!(tabs.active_index(), first);
}

#[test]
fn opening_a_document_replaces_a_pristine_untitled_tab() {
    let mut tabs = TabSet::new(true, NO_WRAP, true);
    tabs.open(document("/tmp/a.md"), None);
    assert_eq!(tabs.len(), 1);
    assert_eq!(
        tabs.active().editor.document().path(),
        Some(std::path::Path::new("/tmp/a.md"))
    );
}

#[test]
fn new_documents_replace_the_start_page_and_are_markdown() {
    let mut tabs = TabSet::new(true, NO_WRAP, true);
    assert!(tabs.active().shows_welcome());
    tabs.new_untitled();
    assert_eq!(tabs.len(), 1);
    assert!(!tabs.active().shows_welcome(), "a new document must be editable");
    assert_eq!(tabs.active().mode, ViewMode::Edit);
    assert!(tabs.active().is_markdown());
    tabs.set_mode(0, ViewMode::Split);
    assert_eq!(tabs.active().mode, ViewMode::Split);
    tabs.close(0);
    assert!(tabs.active().shows_welcome());
}

#[test]
fn moving_tabs_reorders_and_tracks_the_active_tab() {
    let mut tabs = TabSet::new(true, NO_WRAP, true);
    tabs.open(document("/tmp/a.md"), None);
    tabs.open(document("/tmp/b.md"), None);
    tabs.move_tab(1, 0);
    assert_eq!(tabs.active_index(), 0);
    assert_eq!(tabs.tabs()[0].editor.document().display_name(), "b.md");
    assert_eq!(tabs.tabs()[1].editor.document().display_name(), "a.md");
}

#[test]
fn rename_updates_the_matching_tab() {
    let mut tabs = TabSet::new(true, NO_WRAP, true);
    tabs.open(document("/tmp/a.md"), None);
    assert!(tabs.rename_path(std::path::Path::new("/tmp/a.md"), std::path::Path::new("/tmp/b.md")));
    assert_eq!(
        tabs.active().editor.document().path(),
        Some(std::path::Path::new("/tmp/b.md"))
    );
    assert_eq!(tabs.find_path(std::path::Path::new("/tmp/a.md")), None);
}

#[test]
fn missing_files_are_marked_in_the_label() {
    let mut tabs = TabSet::new(true, NO_WRAP, true);
    tabs.open(document("/tmp/missing.md"), None);
    tabs.active_mut().missing = true;
    let mut icons = mdview_ui::MaterialIcons::new();
    let infos = tabs.infos(&mut icons, true, "Untitled");
    assert!(infos[0].label.contains("missing.md"));
    assert!(infos[0].missing);
}

#[test]
fn closing_the_last_tab_keeps_one_empty_tab() {
    let mut tabs = TabSet::new(true, NO_WRAP, true);
    tabs.close(0);
    assert_eq!(tabs.len(), 1);
    assert!(tabs.active().editor.document().path().is_none());
}

#[test]
fn markdown_tabs_open_in_reading_view_and_code_tabs_in_edit_mode() {
    let mut tabs = TabSet::new(true, NO_WRAP, true);
    tabs.open(document("/tmp/notes.md"), None);
    assert_eq!(tabs.active().mode, ViewMode::View);
    assert!(tabs.active().is_markdown());
    tabs.open(document("/tmp/main.rs"), None);
    assert_eq!(tabs.active().mode, ViewMode::Edit);
    assert!(!tabs.active().is_markdown());
    tabs.set_mode(tabs.active_index(), ViewMode::View);
    assert_eq!(tabs.active().mode, ViewMode::Edit);
}

#[test]
fn preview_source_refreshes_with_the_document_revision() {
    let mut tabs = TabSet::new(true, NO_WRAP, true);
    tabs.open(document("/tmp/notes.md"), None);
    let tab = tabs.active_mut();
    assert_eq!(tab.ensure_preview(), "hello\n");
    tab.editor.document_mut().replace_range(0, 0, "# ");
    assert_eq!(tab.ensure_preview(), "# hello\n");
}

#[test]
fn large_markdown_files_force_edit_mode() {
    let text = "x".repeat(10 * 1024 * 1024 + 1);
    let document = Document::from_loaded(PathBuf::from("/tmp/huge.md"), text, Eol::Lf, Encoding::Utf8, false);
    let mut tab = DocumentTab::new(document, None);
    assert!(tab.is_large());
    assert_eq!(tab.mode, ViewMode::Edit);
    tab.set_mode(ViewMode::View);
    assert_eq!(tab.mode, ViewMode::Edit);
    tab.set_mode(ViewMode::Split);
    assert_eq!(tab.mode, ViewMode::Edit);
}

#[test]
fn two_megabyte_markdown_files_disable_the_preview() {
    let text = format!("# Large\n\n{}", "x".repeat(2 * 1024 * 1024 + 1));
    let document = Document::from_loaded(
        PathBuf::from("/tmp/large-preview.md"),
        text,
        Eol::Lf,
        Encoding::Utf8,
        false,
    );
    let mut tab = DocumentTab::new(document, None);
    assert!(tab.is_large());
    assert_eq!(tab.mode, ViewMode::Edit);
    tab.set_mode(ViewMode::Split);
    assert_eq!(tab.mode, ViewMode::Edit);
}

#[test]
fn one_hundred_open_close_cycles_stay_stable() {
    let mut tabs = TabSet::new(true, NO_WRAP, true);
    for index in 0..100 {
        let path = format!("/tmp/cycle-{index}.md");
        tabs.open(document(&path), None);
        let active = tabs.active_index();
        tabs.close(active);
    }
    assert_eq!(tabs.len(), 1);
    assert!(tabs.active().editor.document().path().is_none());
}

#[test]
fn the_active_tab_is_scrolled_into_view() {
    use egui_kittest::kittest::Queryable;
    use std::{cell::Cell, rc::Rc};

    let infos: Vec<TabInfo> = (0..12)
        .map(|index| TabInfo {
            label: format!("document-number-{index}.md"),
            icon: "markdown".to_owned(),
            dirty: false,
            conflict: false,
            missing: false,
        })
        .collect();
    let active = Rc::new(Cell::new(0usize));
    let shown = active.clone();
    let mut icons = crisol::Icons::new();
    let mut harness = Harness::builder()
        .with_size(egui::vec2(700.0, 34.0))
        .build_ui(move |ui| {
            let tabs: Vec<crisol::TabItem<'_>> = infos
                .iter()
                .map(|info| crisol::TabItem::new(&info.label, crisol::TabIcon::None))
                .collect();
            let _ = crisol::show_tab_strip(ui, &mut icons, &tabs, shown.get(), "Close", 0.0, |_, _| {});
        });
    harness.run();
    let visible = |harness: &Harness<'_>, label: &str| {
        let rect = harness.get_by_label(label).rect();
        rect.left() >= 0.0 && rect.right() <= 700.0
    };
    assert!(visible(&harness, "document-number-0.md"));
    // Activating the last tab (Ctrl+Tab, Quick Open, or the explorer) must reveal it.
    active.set(11);
    harness.run();
    assert!(
        visible(&harness, "document-number-11.md"),
        "the active tab stays hidden"
    );
    active.set(0);
    harness.run();
    assert!(visible(&harness, "document-number-0.md"));
}
