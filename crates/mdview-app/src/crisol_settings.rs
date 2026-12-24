//! Crisol settings dialog.
//!
//! The dialog shell, tab rail, rows, switches, and controls come from Crisol. The
//! application still owns the preference values and converts every change into one
//! [`Command`](mdview_ui::Command).

use crisol::egui;
use mdview_i18n::LanguagePreference;
use mdview_theme::{ReadingMargins, ThemeId};
use mdview_ui::Command;

use crisol::components::{Button, ButtonVariant, Component as _, Select};

use crate::app::MdViewApp;

const TAB_APPEARANCE: usize = 0;
const TAB_EDITOR: usize = 1;
const TAB_READING: usize = 2;
const TAB_FILES: usize = 3;
const TAB_MEDIA: usize = 4;
const TAB_ABOUT: usize = 5;

impl MdViewApp {
    pub(crate) fn show_settings_flow(&mut self, ctx: &egui::Context, view: mdview_ui::SettingsView) {
        let title = self.t("Settings");
        let done = self.t("Done");
        let close = self.t("Close");
        let note = format!("MD View {}", env!("CARGO_PKG_VERSION"));
        let tabs = [
            self.t("Appearance"),
            self.t("Editor"),
            self.t("Reading"),
            self.t("Explorer"),
            self.t("Media"),
            self.t("About"),
        ];
        let tab_refs = tabs.iter().map(String::as_str).collect::<Vec<_>>();
        let dialog = crisol::SettingsDialog {
            title: &title,
            tabs: &tab_refs,
            note: &note,
            done: &done,
            close: &close,
        };
        let translations = &self.translations;
        let lang = self.lang;
        let t = |source: &str| translations.t(lang, source);
        let mut command = None;
        let icons = &mut self.crisol_icons;
        let open = &mut self.settings_open;
        crisol::show_settings_dialog(ctx, open, &dialog, |ui, tab| match tab {
            TAB_APPEARANCE => appearance(ui, icons, &view, &t, &mut command),
            TAB_EDITOR => editor(ui, icons, &view, &t, &mut command),
            TAB_READING => reading(ui, icons, &view, &t, &mut command),
            TAB_FILES => files(ui, &view, &t, &mut command),
            TAB_MEDIA => media(ui, &view, &t, &mut command),
            TAB_ABOUT => about(ui, &view, &t, &mut command),
            _ => {}
        });
        if let Some(command) = command {
            self.handle_command(ctx, command);
        }
    }
}

fn appearance(
    ui: &mut egui::Ui,
    icons: &mut crisol::Icons,
    view: &mdview_ui::SettingsView,
    t: &dyn Fn(&str) -> String,
    command: &mut Option<Command>,
) {
    section(ui, t("Appearance"), t("Theme, language, and text size."));
    let mut theme = view.theme_id;
    let options = ThemeId::ALL
        .iter()
        .map(|id| (*id, id.label().to_owned()))
        .collect::<Vec<_>>();
    row(
        ui,
        t("Theme"),
        t("Color family for the editor, preview, and shell."),
        |ui| {
            if Select::new("settings_theme", &mut theme, &options)
                .width(180.0)
                .show(ui)
            {
                *command = Some(Command::SetThemeId(theme));
            }
        },
    );
    let mut follow = view.follow_system;
    if switch_row(
        ui,
        t("Follow system"),
        t("Match the desktop light or dark preference."),
        &mut follow,
    ) {
        *command = Some(Command::SetFollowSystem(follow));
    }
    ui.add_space(4.0);
    let mut language = view.language;
    let language_options = [
        (LanguagePreference::Auto, t("Follow system")),
        (LanguagePreference::English, t("English")),
        (LanguagePreference::Spanish, t("Spanish")),
        (LanguagePreference::Pseudo, t("Pseudo-locale")),
    ];
    row(
        ui,
        t("Language"),
        t("Interface language and pseudo-locale for testing."),
        |ui| {
            if Select::new("settings_language", &mut language, &language_options)
                .width(180.0)
                .show(ui)
            {
                *command = Some(Command::SetLanguage(language));
            }
        },
    );
    let mut zoom = view.zoom;
    let mut changed = false;
    row(
        ui,
        t("Text scale"),
        t("Scale the whole interface from 80% to 200%."),
        |ui| {
            changed = crisol::numeric_stepper(ui, icons, &mut zoom, 0.8..=2.0, 0.1, 112.0, |value| {
                format!("{:.0}%", value * 100.0)
            });
        },
    );
    if changed {
        *command = Some(Command::SetZoom(zoom));
    }
}

fn editor(
    ui: &mut egui::Ui,
    icons: &mut crisol::Icons,
    view: &mdview_ui::SettingsView,
    t: &dyn Fn(&str) -> String,
    command: &mut Option<Command>,
) {
    section(ui, t("Editor"), t("Editing, typography, and split-view behavior."));
    let mut wrap = view.wrap;
    let wrap_options = mdview_ui::Wrap::CHOICES.map(|(choice, label)| (choice, t(label)));
    row(ui, t("Word wrap"), t("Wrap long lines to the editor width."), |ui| {
        if Select::new("settings_wrap", &mut wrap, &wrap_options)
            .width(150.0)
            .show(ui)
        {
            *command = Some(Command::SetWrap(wrap));
        }
    });
    let mut line_numbers = view.line_numbers;
    if switch_row(
        ui,
        t("Line numbers"),
        t("Show the line-number gutter."),
        &mut line_numbers,
    ) {
        *command = Some(Command::ToggleLineNumbers);
    }
    let mut sync = view.sync_scroll;
    if switch_row(
        ui,
        t("Synchronize scrolling"),
        t("Keep the editor and reading view on the same source line."),
        &mut sync,
    ) {
        *command = Some(Command::ToggleSyncScroll);
    }

    let mut style = view.editor_style;
    let mut changed = false;
    row(
        ui,
        t("Font size"),
        t("Monospace size for the editor and code blocks."),
        |ui| {
            changed |= crisol::numeric_stepper(ui, icons, &mut style.font_size, 10.0..=22.0, 0.5, 112.0, |value| {
                format!("{value:.1} px")
            });
        },
    );
    row(ui, t("Line height"), t("Vertical spacing between editor rows."), |ui| {
        changed |= crisol::numeric_stepper(ui, icons, &mut style.line_height, 1.1..=2.0, 0.05, 112.0, |value| {
            format!("{value:.2}×")
        });
    });
    let mut beyond = style.scroll_beyond_last_line;
    if switch_row(
        ui,
        t("Scroll beyond last line"),
        t("Let the final line reach the top of the editor."),
        &mut beyond,
    ) {
        style.scroll_beyond_last_line = beyond;
        changed = true;
    }
    let mut guides = style.indent_guides;
    if switch_row(
        ui,
        t("Indent guides"),
        t("Draw subtle guides for each indentation level."),
        &mut guides,
    ) {
        style.indent_guides = guides;
        changed = true;
    }
    let options = [
        (mdview_editor::WhitespaceMode::None, t("Never")),
        (mdview_editor::WhitespaceMode::Selection, t("Selection")),
        (mdview_editor::WhitespaceMode::All, t("All")),
    ];
    let mut whitespace = style.whitespace;
    row(
        ui,
        t("Render whitespace"),
        t("Show spaces and tabs all the time, in the selection, or never."),
        |ui| {
            if Select::new("settings_whitespace", &mut whitespace, &options)
                .width(150.0)
                .show(ui)
            {
                style.whitespace = whitespace;
                changed = true;
            }
        },
    );
    if changed {
        *command = Some(Command::SetEditorStyle(style));
    }
}

fn reading(
    ui: &mut egui::Ui,
    icons: &mut crisol::Icons,
    view: &mdview_ui::SettingsView,
    t: &dyn Fn(&str) -> String,
    command: &mut Option<Command>,
) {
    section(ui, t("Reading"), t("Markdown width, margins, and per-area text sizes."));
    let mut percent = view.reading_margins.percent();
    let mut changed = false;
    row(
        ui,
        t("Margins"),
        t("Left and right margins as a percentage of the pane."),
        |ui| {
            changed = crisol::numeric_stepper(
                ui,
                icons,
                &mut percent,
                ReadingMargins::MIN_PERCENT..=ReadingMargins::MAX_PERCENT,
                1.0,
                112.0,
                |value| format!("{value:.0}%"),
            );
        },
    );
    if changed {
        *command = Some(Command::SetReadingMargins(ReadingMargins::new(percent)));
    }

    let mut typography = view.typography;
    let mut typography_changed = false;
    for (title, description, value, range) in [
        (
            t("Body text"),
            "Paragraphs, lists, quotes, and alerts.",
            &mut typography.body,
            10.0..=22.0,
        ),
        (
            t("Headings"),
            "Base heading size; lower levels scale down.",
            &mut typography.headings,
            16.0..=48.0,
        ),
        (t("Code"), "Fenced and inline code.", &mut typography.code, 9.0..=22.0),
        (
            t("Tables"),
            "Table headers and cells.",
            &mut typography.tables,
            9.0..=22.0,
        ),
        (
            t("Equations"),
            "Inline and display math size.",
            &mut typography.math,
            10.0..=36.0,
        ),
    ] {
        row(ui, title, t(description), |ui| {
            typography_changed |=
                crisol::numeric_stepper(ui, icons, value, range, 0.5, 112.0, |value| format!("{value:.1} px"));
        });
    }
    if typography_changed {
        *command = Some(Command::SetReadingTypography(typography));
    }
}

fn files(ui: &mut egui::Ui, view: &mdview_ui::SettingsView, t: &dyn Fn(&str) -> String, command: &mut Option<Command>) {
    section(ui, t("Explorer"), t("What the workspace tree lists."));
    let mut hidden = view.show_hidden;
    if switch_row(
        ui,
        t("Show hidden files"),
        t("Include dotfiles and dot-directories."),
        &mut hidden,
    ) {
        *command = Some(Command::ToggleShowHidden);
    }
    let mut gitignore = view.respect_gitignore;
    if switch_row(
        ui,
        t("Respect .gitignore"),
        t("Hide ignored paths in Git repositories."),
        &mut gitignore,
    ) {
        *command = Some(Command::ToggleRespectGitignore);
    }
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        if Button::new(&t("Open Folder…"))
            .variant(ButtonVariant::Secondary)
            .show(ui)
            .clicked()
        {
            *command = Some(Command::OpenFolder);
        }
        if Button::new(&t("Close Folder"))
            .variant(ButtonVariant::Secondary)
            .show(ui)
            .clicked()
        {
            *command = Some(Command::CloseFolder);
        }
    });
}

fn media(ui: &mut egui::Ui, view: &mdview_ui::SettingsView, t: &dyn Fn(&str) -> String, command: &mut Option<Command>) {
    section(ui, t("Media"), t("Images, SVG animation, and motion."));
    let mut remote = view.remote_images;
    if switch_row(
        ui,
        t("Load remote images"),
        t("Fetch images referenced by an https URL."),
        &mut remote,
    ) {
        *command = Some(Command::ToggleRemoteMedia);
    }
    let mut private = view.private_networks;
    if switch_row(
        ui,
        t("Allow private network images"),
        t("Permit images from localhost and private ranges."),
        &mut private,
    ) && remote
    {
        *command = Some(Command::TogglePrivateNetworks);
    }
    let mut animate = view.animate_svg;
    if switch_row(
        ui,
        t("Play SVG animations"),
        t("Animate SVG images in the reading view."),
        &mut animate,
    ) {
        *command = Some(Command::ToggleAnimations);
    }
    let mut reduce = view.reduce_motion;
    if switch_row(ui, t("Reduce motion"), t("Pause non-essential animation."), &mut reduce) {
        *command = Some(Command::ToggleReduceMotion);
    }
}

fn about(ui: &mut egui::Ui, view: &mdview_ui::SettingsView, t: &dyn Fn(&str) -> String, command: &mut Option<Command>) {
    section(ui, t("About MD View"), t("A native Markdown, text, and code editor."));
    ui.label(format!("MD View {}", env!("CARGO_PKG_VERSION")));
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(t("Rendered with egui, Crisol, and a block-virtualized reading view."))
            .small()
            .weak(),
    );
    ui.add_space(14.0);
    let mut auto = view.auto_updates;
    if switch_row(
        ui,
        t("Update automatically"),
        t("When MD View opens, check for a new version and download it. You choose when to install."),
        &mut auto,
    ) {
        *command = Some(Command::ToggleAutoUpdates);
    }
    if Button::new(&t("Check for Updates…"))
        .variant(ButtonVariant::Secondary)
        .show(ui)
        .clicked()
    {
        *command = Some(Command::CheckUpdates);
    }
    ui.add_space(14.0);
    ui.label(
        egui::RichText::new(format!(
            "{} {:.1} KB / 1024 KB",
            t("Diagnostic log:"),
            view.log_bytes as f64 / 1024.0
        ))
        .small()
        .weak(),
    );
    if Button::new(&t("Open Logs Folder"))
        .variant(ButtonVariant::Secondary)
        .show(ui)
        .clicked()
    {
        *command = Some(Command::OpenLogs);
    }
}

fn section(ui: &mut egui::Ui, title: String, description: String) {
    crisol::settings_section(ui, &title, &description);
}

fn row(ui: &mut egui::Ui, title: String, description: String, control: impl FnOnce(&mut egui::Ui)) {
    crisol::settings_row(ui, &title, &description, control);
}

fn switch_row(ui: &mut egui::Ui, title: String, description: String, value: &mut bool) -> bool {
    crisol::settings_switch(ui, &title, &description, value)
}
