//! Open document tabs.
//!
//! A tab owns one editor and one document. Opening a path that is already open selects the
//! existing tab instead of creating a duplicate. The set also owns the editor presentation
//! settings (theme, wrap, line numbers) so every tab stays consistent.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use crisol::core::state::{self, Documents};
use mdview_editor::{Editor, EditorStyle};
use mdview_markdown::is_markdown_path;
use mdview_model::Document;
use mdview_render::Preview;

use crate::viewers::ViewerInstance;

/// Larger Markdown files keep the editor only, so scrolling and typing never wait for layout.
const PREVIEW_MAX_BYTES: usize = 2 * 1024 * 1024;
const PREVIEW_MAX_LINES: usize = 50_000;

pub use mdview_ui::ViewMode;

use mdview_ui::Wrap;

/// One open document and its disk reconciliation state.
pub struct DocumentTab {
    /// The editor and its document.
    pub editor: Editor,
    /// The rendered Markdown view and its scroll state.
    pub preview: Preview,
    /// Plugin viewer for read-only formats (images today; PDF or video later).
    pub viewer: Option<Box<dyn ViewerInstance>>,
    /// Spreadsheet view of a delimited file (CSV, TSV, …); `None` for other documents.
    pub(crate) grid: Option<crate::grid_view::GridView>,
    /// The active presentation.
    pub mode: ViewMode,
    /// The file modification time recorded after the last load or save.
    pub disk_mtime: Option<SystemTime>,
    /// Whether the file changed on disk while this tab had unsaved edits.
    pub conflict: bool,
    /// Whether the backing file no longer exists.
    pub missing: bool,
    /// Whether this is the start page rather than a document the user asked for.
    pub(crate) welcome: bool,
    /// Fraction of the split used by the preview (0.2–0.8).
    pub split_ratio: f32,
    /// The split pane the user scrolled last; the other pane follows it.
    pub(crate) sync_leader: Option<crate::split::Pane>,
    /// The document revision seen by the last split sync, to detect edits.
    pub(crate) sync_revision: Option<u64>,
    /// Overshoot paints already reported for this tab's panes.
    pub(crate) sync_overshoots: u64,
    /// Whether the last split frame scrolled or re-synchronized a pane.
    pub(crate) sync_active: bool,
    /// Whether the split leader was at its end before the last re-layout.
    pub(crate) sync_leader_at_end: bool,
    /// The split leader's maximum offset when the end state was recorded.
    pub(crate) sync_leader_max: f32,
    preview_revision: Option<u64>,
    pub(crate) preview_source: String,
}

impl DocumentTab {
    /// Build a tab from a document.
    pub fn new(document: Document, disk_mtime: Option<SystemTime>) -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let large = document.len_bytes() > PREVIEW_MAX_BYTES || document.line_count() > PREVIEW_MAX_LINES;
        let viewer = document.path().and_then(crate::viewers::create);
        let grid = crate::grid_view::GridView::applies(document.path(), document.len_bytes())
            .then(crate::grid_view::GridView::default);
        let previewable =
            viewer.is_some() || grid.is_some() || (!large && document.path().is_some_and(is_markdown_path));
        let mode = if previewable { ViewMode::View } else { ViewMode::Edit };
        log::debug!(
            "document mode path={} mode={} can_edit={} can_view={} can_split={}",
            document
                .path()
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "untitled".to_owned()),
            mode.as_setting(),
            viewer.is_none(),
            previewable,
            is_markdown_path(document.path().unwrap_or(std::path::Path::new(""))) && !large,
        );
        let mut editor = Editor::new(document);
        editor.set_identity(NEXT_ID.fetch_add(1, Ordering::Relaxed));
        Self {
            editor,
            preview: Preview::new(),
            viewer,
            grid,
            mode,
            disk_mtime,
            conflict: false,
            missing: false,
            welcome: false,
            split_ratio: 0.5,
            sync_leader: None,
            sync_revision: None,
            sync_overshoots: 0,
            sync_active: false,
            sync_leader_at_end: false,
            sync_leader_max: 0.0,
            preview_revision: None,
            preview_source: String::new(),
        }
    }

    /// The file name, or `untitled` for a document without a file.
    pub fn name(&self, untitled: &str) -> String {
        let document = self.editor.document();
        if document.path().is_some() {
            document.display_name()
        } else {
            untitled.to_owned()
        }
    }

    /// The tab label: the file name and a dirty marker.
    pub fn label(&self, untitled: &str) -> String {
        let name = self.name(untitled);
        let marker = if self.editor.document().is_dirty() { " •" } else { "" };
        format!("{name}{marker}")
    }

    /// Whether the tab is a Markdown document that can be read. A document without a file
    /// yet is Markdown, so a new note has the formatting bar and the preview at once.
    pub fn is_markdown(&self) -> bool {
        self.editor.document().path().is_none_or(is_markdown_path)
    }

    /// Whether the start page is shown: no file, no text, and no explicit New command.
    pub fn shows_welcome(&self) -> bool {
        self.welcome && pristine_untitled(self)
    }

    /// Whether the document has a grid view (a delimited file within the grid size limit).
    pub fn is_table(&self) -> bool {
        self.grid.is_some()
    }

    /// Whether the document is painted by a read-only viewer plugin.
    pub fn is_viewer(&self) -> bool {
        self.viewer.is_some()
    }

    /// The viewer plugin name, if any.
    pub fn viewer_name(&self) -> Option<&'static str> {
        self.viewer.as_ref().map(|viewer| viewer.name())
    }

    /// Whether the document is in large-file mode.
    pub fn is_large(&self) -> bool {
        self.editor.status().large_mode
            || self.editor.document().len_bytes() > PREVIEW_MAX_BYTES
            || self.editor.document().line_count() > PREVIEW_MAX_LINES
    }

    /// Set the presentation, refusing preview modes for non-Markdown and large files.
    pub fn set_mode(&mut self, mode: ViewMode) {
        self.mode = if self.is_viewer() {
            ViewMode::View
        } else if mode.shows_preview() && !self.is_table() && (!self.is_markdown() || self.is_large()) {
            ViewMode::Edit
        } else {
            mode
        };
    }

    /// Refresh the cached Markdown source when the document revision changes.
    pub fn ensure_preview(&mut self) -> &str {
        let revision = self.editor.document().revision();
        if self.preview_revision != Some(revision) {
            self.preview_source = self.editor.document().snapshot();
            self.preview_revision = Some(revision);
        }
        &self.preview_source
    }

    /// The view scroll offset for the session.
    pub fn view_scroll(&self) -> f32 {
        self.preview.scroll_offset()
    }

    /// Restore a view scroll offset from the session.
    pub fn restore_view_scroll(&mut self, offset: f32) {
        self.preview.set_scroll_offset(offset);
    }

    /// Restore the split ratio from the session.
    pub fn restore_split_ratio(&mut self, ratio: f32) {
        if ratio.is_finite() {
            self.split_ratio = ratio.clamp(0.2, 0.8);
        }
    }
}

/// What crisol needs to know about a tab: its title and whether closing it loses work.
impl state::Document for DocumentTab {
    fn title(&self) -> &str {
        self.editor
            .document()
            .path()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .unwrap_or_default()
    }

    fn is_dirty(&self) -> bool {
        self.editor.document().is_dirty()
    }
}

/// A matching tab summary for the tab bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabInfo {
    /// Visible label.
    pub label: String,
    /// Material icon identifier for the document.
    pub icon: String,
    /// Whether the document has unsaved changes.
    pub dirty: bool,
    /// Whether the file changed on disk while dirty.
    pub conflict: bool,
    /// Whether the backing file is gone.
    pub missing: bool,
}

/// The set of open documents.
pub struct TabSet {
    /// Order and active tab; never empty.
    docs: Documents<DocumentTab>,
    light: bool,
    wrap: Wrap,
    line_numbers: bool,
    style: EditorStyle,
}

impl TabSet {
    /// Start with one untitled document.
    pub fn new(light: bool, wrap: Wrap, line_numbers: bool) -> Self {
        let mut tab = DocumentTab::new(Document::untitled(), None);
        tab.welcome = true;
        tab.editor.set_light(light);
        set_editor_view(&mut tab.editor, wrap, line_numbers, EditorStyle::default());
        Self {
            docs: Documents::with_items(vec![tab]),
            light,
            wrap,
            line_numbers,
            style: EditorStyle::default(),
        }
    }

    /// Number of open tabs.
    pub fn len(&self) -> usize {
        self.docs.len()
    }

    /// The active tab index.
    pub fn active_index(&self) -> usize {
        self.docs.active_index()
    }

    /// All tabs.
    pub fn tabs(&self) -> &[DocumentTab] {
        self.docs.items()
    }

    /// The active tab.
    pub fn active(&self) -> &DocumentTab {
        &self.docs.items()[self.docs.active_index()]
    }

    /// The active tab, mutably.
    pub fn active_mut(&mut self) -> &mut DocumentTab {
        let index = self.docs.active_index();
        &mut self.docs.items_mut()[index]
    }

    /// The active editor.
    pub fn editor(&self) -> &Editor {
        &self.active().editor
    }

    /// The active editor, mutably.
    pub fn editor_mut(&mut self) -> &mut Editor {
        &mut self.active_mut().editor
    }

    /// One tab by index, mutably.
    pub fn tab_mut(&mut self, index: usize) -> Option<&mut DocumentTab> {
        self.docs.get_mut(index)
    }

    /// Select a presentation mode for one tab.
    pub fn set_mode(&mut self, index: usize, mode: ViewMode) {
        if let Some(tab) = self.docs.get_mut(index) {
            tab.set_mode(mode);
            if matches!(tab.mode, ViewMode::Edit | ViewMode::Split) && !tab.is_viewer() {
                tab.editor.request_focus();
            }
        }
    }

    /// Give the active editor keyboard focus when it is visible.
    pub fn focus_active_editor(&mut self) {
        if let Some(tab) = self.docs.active_mut()
            && matches!(tab.mode, ViewMode::Edit | ViewMode::Split)
            && !tab.is_viewer()
        {
            tab.editor.request_focus();
        }
    }

    /// Reapply the set's view settings to one tab, for example after a reload.
    pub fn configure(&mut self, index: usize) {
        if let Some(tab) = self.docs.get_mut(index) {
            set_editor_view(&mut tab.editor, self.wrap, self.line_numbers, self.style);
            tab.editor.set_light(self.light);
        }
    }

    /// Select a tab by index.
    pub fn set_active(&mut self, index: usize) {
        if self.docs.set_active(index) {
            self.focus_active_editor();
        }
    }

    /// Find a tab by its editor identity, which survives reordering.
    pub fn find_identity(&self, identity: u64) -> Option<usize> {
        self.tabs().iter().position(|tab| tab.editor.identity() == identity)
    }

    /// Find an open tab for a path.
    pub fn find_path(&self, path: &Path) -> Option<usize> {
        self.tabs()
            .iter()
            .position(|tab| tab.editor.document().path() == Some(path))
    }

    /// Open a document, reusing an existing tab for the same path.
    pub fn open(&mut self, document: Document, disk_mtime: Option<SystemTime>) -> usize {
        if let Some(path) = document.path()
            && let Some(index) = self.find_path(path)
        {
            self.docs.set_active(index);
            self.focus_active_editor();
            return index;
        }
        if self.docs.len() == 1 && self.docs.get(0).is_some_and(pristine_untitled) {
            self.docs.clear();
        }
        let mut tab = DocumentTab::new(document, disk_mtime);
        self.apply_view(&mut tab);
        let index = self.docs.push_active(tab);
        self.focus_active_editor();
        index
    }

    /// Add a new untitled tab, replacing the start page when it is the only tab.
    pub fn new_untitled(&mut self) -> usize {
        if self.docs.len() == 1 && self.docs.get(0).is_some_and(DocumentTab::shows_welcome) {
            self.docs.clear();
        }
        let mut tab = DocumentTab::new(Document::untitled(), None);
        self.apply_view(&mut tab);
        let index = self.docs.push_active(tab);
        self.focus_active_editor();
        index
    }

    /// Move a tab to another position.
    pub fn move_tab(&mut self, from: usize, to: usize) {
        if to >= self.docs.len() || from == to {
            return;
        }
        if let Some(tab) = self.docs.remove(from) {
            self.docs.insert(to, tab);
            self.docs.set_active(to);
        }
    }

    /// Update a tab path after an in-app rename.
    pub fn rename_path(&mut self, from: &Path, to: &Path) -> bool {
        if let Some(index) = self.find_path(from)
            && let Some(tab) = self.docs.get_mut(index)
        {
            tab.editor.document_mut().set_path(to.to_path_buf());
            if let Some(viewer) = tab.viewer.as_mut() {
                viewer.rename_path(to);
            }
            tab.missing = false;
            return true;
        }
        false
    }

    /// Restore a scroll offset for a tab.
    pub fn set_scroll_offset(&mut self, index: usize, offset: f32) {
        if let Some(tab) = self.docs.get_mut(index) {
            tab.editor.set_scroll_offset(offset);
        }
    }

    /// Close a tab. Closing the last tab goes back to the start page.
    pub fn close(&mut self, index: usize) {
        if self.docs.remove(index).is_some() && self.docs.is_empty() {
            self.new_untitled();
            self.active_mut().welcome = true;
        }
    }

    /// Summaries for the tab bar.
    pub fn infos(&self, icons: &mut mdview_ui::MaterialIcons, light: bool, untitled: &str) -> Vec<TabInfo> {
        self.tabs()
            .iter()
            .map(|tab| TabInfo {
                label: tab.label(untitled),
                icon: tab
                    .editor
                    .document()
                    .path()
                    .map(|path| icons.file_icon(path, light))
                    .unwrap_or_else(|| icons.file_icon(Path::new("untitled.md"), light)),
                dirty: tab.editor.document().is_dirty(),
                conflict: tab.conflict,
                missing: tab.missing,
            })
            .collect()
    }

    /// Whether any tab has unsaved changes.
    pub fn any_dirty(&self) -> bool {
        self.docs.any_dirty()
    }

    /// The first tab with unsaved changes.
    pub fn first_dirty(&self) -> Option<usize> {
        self.tabs().iter().position(|tab| tab.editor.document().is_dirty())
    }

    /// Update the light/dark syntax palette on every tab.
    pub fn set_light(&mut self, light: bool) {
        self.light = light;
        for tab in self.docs.items_mut() {
            tab.editor.set_light(light);
        }
    }

    /// Update wrap and line-number settings on every tab.
    pub fn set_view(&mut self, wrap: Wrap, line_numbers: bool) {
        self.wrap = wrap;
        self.line_numbers = line_numbers;
        let style = self.style;
        for tab in self.docs.items_mut() {
            set_editor_view(&mut tab.editor, wrap, line_numbers, style);
        }
    }

    /// Update the shared editor style on every tab.
    pub fn set_style(&mut self, style: EditorStyle) {
        self.style = style.sanitized();
        let style = self.style;
        for tab in self.docs.items_mut() {
            tab.editor.set_style(style);
        }
    }

    /// Apply the current settings to a newly opened tab.
    fn apply_view(&self, tab: &mut DocumentTab) {
        set_editor_view(&mut tab.editor, self.wrap, self.line_numbers, self.style);
        tab.editor.set_light(self.light);
    }
}

fn pristine_untitled(tab: &DocumentTab) -> bool {
    let document = tab.editor.document();
    document.path().is_none() && document.is_empty() && !document.is_dirty()
}

fn set_editor_view(editor: &mut Editor, wrap: Wrap, line_numbers: bool, style: EditorStyle) {
    if !editor.status().large_mode {
        editor.set_wrap(if editor.is_markdown() { wrap.markdown } else { wrap.code });
    }
    editor.set_line_numbers(line_numbers);
    editor.set_style(style);
}

#[cfg(test)]
#[path = "tabs_tests.rs"]
mod tests;
