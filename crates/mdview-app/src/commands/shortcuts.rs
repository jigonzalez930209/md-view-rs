//! Keyboard shortcut dispatch.

use crisol::commands::{Key, KeyChord, Modifiers, to_egui_key, to_egui_modifiers};
use crisol::egui;
use mdview_ui::Command;

use crate::app::MdViewApp;

impl MdViewApp {
    /// Consume a shortcut written in crisol's chord syntax: `CmdOrCtrl` is the platform
    /// command key (⌘ on macOS, Ctrl elsewhere).
    fn consume_shortcut(&self, ctx: &egui::Context, text: &str) -> bool {
        let Some(chord) = KeyChord::parse(text) else {
            log::warn!("invalid shortcut in application code: {text}");
            return false;
        };
        consume_chord(ctx, chord)
    }

    pub(super) fn ensure_edit_mode(&mut self, ctx: &egui::Context) {
        if self.tabs.active().mode == mdview_ui::ViewMode::View {
            self.handle_command(ctx, Command::SetMode(mdview_ui::ViewMode::Edit));
        }
    }

    /// Whether keys go to a Markdown document's editor, where Cmd+B/I/U/K format text.
    fn markdown_editor_focused(&self) -> bool {
        let tab = self.tabs.active();
        tab.mode != mdview_ui::ViewMode::View
            && !tab.is_viewer()
            && self.tabs.editor().is_markdown()
            && self.tabs.editor().has_focus()
    }

    pub(crate) fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if self.dialogs.is_open() || self.close_prompt_open || self.closing_tab.is_some() || self.math_editor_open() {
            return;
        }
        let alt_menu = if self.consume_shortcut(ctx, "Alt+F") {
            Some(0)
        } else if self.consume_shortcut(ctx, "Alt+E") {
            Some(1)
        } else if self.consume_shortcut(ctx, "Alt+V") {
            Some(2)
        } else if self.consume_shortcut(ctx, "Alt+G") {
            Some(3)
        } else if self.consume_shortcut(ctx, "Alt+H") {
            Some(4)
        } else if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::F10)) {
            Some(0)
        } else {
            None
        };
        if let Some(group) = alt_menu {
            log::debug!("keyboard menu group={group}");
            self.keyboard_menu.open(group);
            // Alt+F/E/V/G/H also produces a text event in some backends. The menu owns
            // the key; the focused editor must not insert the letter.
            consume_text_events(ctx);
            return;
        }
        if self.tabs.active().conflict {
            if self.consume_shortcut(ctx, "Alt+R") {
                let index = self.tabs.active_index();
                self.apply_conflict(index, crate::conflict::ConflictAction::Reload, ctx);
                consume_text_events(ctx);
                return;
            }
            if self.consume_shortcut(ctx, "Alt+K") {
                let index = self.tabs.active_index();
                self.apply_conflict(index, crate::conflict::ConflictAction::KeepMine, ctx);
                consume_text_events(ctx);
                return;
            }
        }
        if self.consume_shortcut(ctx, "CmdOrCtrl+N") {
            self.new_document(ctx);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+Shift+O") {
            self.ask_open_folder();
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+O") {
            self.ask_open();
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+Shift+S") {
            self.handle_command(ctx, Command::SaveAs);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+S") {
            self.request_save(false);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+Shift+T") {
            self.handle_command(ctx, Command::ReopenClosedTab);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+W") {
            self.close_tab(self.tabs.active_index(), ctx);
        } else if !self.grid_focused() && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::F2))
        {
            self.handle_command(ctx, Command::RenameFile);
        } else if self.consume_shortcut(ctx, "Alt+Left") {
            self.handle_command(ctx, Command::Back);
        } else if self.consume_shortcut(ctx, "Alt+Right") {
            self.handle_command(ctx, Command::Forward);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+Shift+F") {
            self.handle_command(ctx, Command::SearchWorkspace);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+F") {
            self.handle_command(ctx, Command::Find);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+H") {
            self.handle_command(ctx, Command::Replace);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+G") {
            self.handle_command(ctx, Command::GotoLine);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+Shift+M") {
            self.handle_command(ctx, Command::InsertLatexBlock);
        } else if self.consume_shortcut(ctx, "Alt+Equals") {
            // Word's "insert new equation". Alt+= also types "=" on some backends.
            consume_text_events(ctx);
            self.handle_command(ctx, Command::EquationEditor);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+Shift+E") {
            self.handle_command(ctx, Command::SetMode(mdview_ui::ViewMode::Split));
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+E") {
            let mode = self.tabs.active().mode;
            let next = if mode == mdview_ui::ViewMode::Edit {
                mdview_ui::ViewMode::View
            } else {
                mdview_ui::ViewMode::Edit
            };
            self.handle_command(ctx, Command::SetMode(next));
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+Shift+P") {
            self.handle_command(ctx, Command::CommandPalette);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+P") {
            self.handle_command(ctx, Command::QuickOpen);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+Comma") {
            self.handle_command(ctx, Command::Settings);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+Equals") {
            let zoom = ctx.zoom_factor() + 0.1;
            self.handle_command(ctx, Command::SetZoom(zoom));
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+Minus") {
            let zoom = ctx.zoom_factor() - 0.1;
            self.handle_command(ctx, Command::SetZoom(zoom));
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+0") {
            self.handle_command(ctx, Command::SetZoom(1.0));
        } else if !self.markdown_editor_focused() && self.consume_shortcut(ctx, "CmdOrCtrl+B") {
            // In a focused Markdown editor Cmd+B is Bold; the editor handles it.
            self.sidebar.open = !self.sidebar.open;
            self.sync_session();
        } else if consume_chord(ctx, KeyChord::new(Modifiers::CTRL | Modifiers::SHIFT, Key::Tab)) {
            self.handle_command(ctx, Command::PreviousTab);
        } else if consume_chord(ctx, KeyChord::new(Modifiers::CTRL, Key::Tab)) {
            self.handle_command(ctx, Command::NextTab);
        } else if self.consume_shortcut(ctx, "CmdOrCtrl+Q") {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

/// The shortcut that runs a command, as the platform writes it.
pub(crate) fn shortcut_label(command: &Command) -> Option<String> {
    let text = match command {
        Command::New => "Ctrl+N",
        Command::Open => "Ctrl+O",
        Command::OpenFolder => "Ctrl+Shift+O",
        Command::Save => "Ctrl+S",
        Command::SaveAs => "Ctrl+Shift+S",
        Command::CloseTab => "Ctrl+W",
        Command::ReopenClosedTab => "Ctrl+Shift+T",
        Command::RenameFile => "F2",
        Command::Find => "Ctrl+F",
        Command::Replace => "Ctrl+H",
        Command::GotoLine => "Ctrl+G",
        Command::SearchWorkspace => "Ctrl+Shift+F",
        Command::InsertLatexBlock => "Ctrl+Shift+M",
        Command::EquationEditor => "Alt+=",
        Command::SetMode(mdview_ui::ViewMode::Split) => "Ctrl+Shift+E",
        Command::ToggleSidebar => "Ctrl+B",
        Command::Back => "Alt+Left",
        Command::Forward => "Alt+Right",
        Command::NextTab => "Ctrl+Tab",
        Command::PreviousTab => "Ctrl+Shift+Tab",
        Command::QuickOpen => "Ctrl+P",
        Command::Settings => "Ctrl+,",
        Command::Quit => "Ctrl+Q",
        _ => return None,
    };
    Some(crate::crisol_menu::platform_shortcut(text))
}

/// Drop text events produced by an Alt shortcut so the focused editor cannot insert the key.
fn consume_text_events(ctx: &egui::Context) {
    ctx.input_mut(|input| {
        input.events.retain(|event| !matches!(event, egui::Event::Text(_)));
    });
}

/// Consume one chord this frame. Ctrl+Tab is built with the literal Control key, so it stays
/// Control+Tab on macOS instead of becoming ⌘+Tab, the system app switcher.
fn consume_chord(ctx: &egui::Context, chord: KeyChord) -> bool {
    let shortcut = egui::KeyboardShortcut::new(to_egui_modifiers(chord.modifiers), to_egui_key(chord.key));
    ctx.input_mut(|input| input.consume_shortcut(&shortcut))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every chord the app passes to `consume_shortcut`. An unparsable chord only logs a
    /// warning at runtime, so the shortcut would silently stop working.
    const APP_SHORTCUTS: &[&str] = &[
        "Alt+Equals",
        "Alt+E",
        "Alt+F",
        "Alt+G",
        "Alt+H",
        "Alt+K",
        "Alt+Left",
        "Alt+R",
        "Alt+Right",
        "Alt+V",
        "CmdOrCtrl+Minus",
        "CmdOrCtrl+Comma",
        "CmdOrCtrl+Equals",
        "CmdOrCtrl+0",
        "CmdOrCtrl+B",
        "CmdOrCtrl+E",
        "CmdOrCtrl+F",
        "CmdOrCtrl+G",
        "CmdOrCtrl+H",
        "CmdOrCtrl+N",
        "CmdOrCtrl+O",
        "CmdOrCtrl+P",
        "CmdOrCtrl+Q",
        "CmdOrCtrl+S",
        "CmdOrCtrl+Shift+E",
        "CmdOrCtrl+Shift+F",
        "CmdOrCtrl+Shift+M",
        "CmdOrCtrl+Shift+O",
        "CmdOrCtrl+Shift+P",
        "CmdOrCtrl+Shift+S",
        "CmdOrCtrl+Shift+T",
        "CmdOrCtrl+W",
    ];

    #[test]
    fn every_app_shortcut_parses_with_the_platform_command_key() {
        let unparsed: Vec<&str> = APP_SHORTCUTS
            .iter()
            .copied()
            .filter(|text| KeyChord::parse(text).is_none())
            .collect();
        assert!(unparsed.is_empty(), "these shortcuts do not parse: {unparsed:?}");
        for text in APP_SHORTCUTS {
            let chord = KeyChord::parse(text);
            if let Some(chord) = chord
                && text.starts_with("CmdOrCtrl")
            {
                let modifiers = to_egui_modifiers(chord.modifiers);
                assert!(
                    modifiers.command && !modifiers.mac_cmd && !modifiers.ctrl,
                    "{text}: {modifiers:?}"
                );
            }
        }
    }

    #[test]
    fn every_shortcut_in_the_source_is_listed() {
        let mut found = Vec::new();
        for file in [
            "src/commands/shortcuts.rs",
            "src/commands/mod.rs",
            "src/menu_keyboard.rs",
        ] {
            let Ok(source) = std::fs::read_to_string(file) else {
                continue;
            };
            for part in source.split("consume_shortcut(ctx, \"").skip(1) {
                if let Some(end) = part.find('"') {
                    found.push(part[..end].to_owned());
                }
            }
        }
        for text in found {
            assert!(
                APP_SHORTCUTS.contains(&text.as_str()),
                "{text} is missing from APP_SHORTCUTS"
            );
        }
    }

    #[test]
    fn tab_switching_keeps_the_literal_control_key() {
        let modifiers = to_egui_modifiers(Modifiers::CTRL);
        assert!(modifiers.ctrl && !modifiers.command && !modifiers.mac_cmd);
    }
}
