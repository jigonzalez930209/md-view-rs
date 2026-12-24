//! Crisp search popover.
//!
//! The document/workspace search model stays in the app; this module only paints it with
//! Crisp's popover, text field, navigation tabs, and scroll area.

use crisol::egui;
use mdview_ui::{SearchAction, SearchScope, SearchView};

use crisol::components::{Button, ButtonVariant, Component as _};

/// Width of the panel and its distance from the window edges.
const WIDTH: f32 = 420.0;
const MARGIN: f32 = 12.0;
/// Below the title bar and the tab strip, so the mode switch stays reachable.
const TOP: f32 = 72.0;

pub(crate) fn show_search(ctx: &egui::Context, view: SearchView<'_>) -> Option<SearchAction> {
    let t = |source: &str| view.translations.t(view.lang, source);
    let title = t("Search");
    let close_label = t("Close");
    let document_label = t("This document");
    let workspace_label = t("Workspace");
    let hint = if view.scope == SearchScope::Workspace {
        t("Search workspace")
    } else {
        t("Search this document")
    };
    let count = view.hits.len();
    // The search functions ignore shorter queries; "0 results" would be wrong for them.
    let count_label = match view.query.trim().len() {
        0 => String::new(),
        1 => t("Type at least 2 characters."),
        _ => format!("{} {}", count, if count == 1 { t("result") } else { t("results") }),
    };
    let mut action = None;

    // At the right edge, so the document stays readable while its results are open.
    let screen = ctx.content_rect();
    let width = WIDTH.min(screen.width() - 2.0 * MARGIN);
    let query_text = view.query.clone();
    show_panel(
        ctx,
        egui::pos2(screen.right() - width - MARGIN, screen.top() + TOP),
        width,
        |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).strong().size(13.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crisol::close_glyph(ui, 14.0, &close_label) {
                        action = Some(SearchAction::Close);
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if Button::new(&document_label)
                    .variant(ButtonVariant::Ghost)
                    .selected(view.scope == SearchScope::Document)
                    .show(ui)
                    .clicked()
                    && view.scope != SearchScope::Document
                {
                    action = Some(SearchAction::Scope(SearchScope::Document));
                }
                if Button::new(&workspace_label)
                    .variant(ButtonVariant::Ghost)
                    .selected(view.scope == SearchScope::Workspace)
                    .show(ui)
                    .clicked()
                    && view.scope != SearchScope::Workspace
                {
                    action = Some(SearchAction::Scope(SearchScope::Workspace));
                }
            });
            ui.add_space(4.0);
            let query = crisol::text_field(ui, view.query, &hint, ui.available_width());
            if view.focus {
                query.request_focus();
                // Typing replaces the previous search instead of appending to it.
                let mut state = egui::TextEdit::load_state(ctx, query.id).unwrap_or_default();
                let end = egui::text::CCursor::new(view.query.chars().count());
                state
                    .cursor
                    .set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), end)));
                egui::TextEdit::store_state(ctx, query.id, state);
            }
            if query.changed() {
                action = Some(SearchAction::Changed);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if view.running {
                    ui.spinner();
                }
                ui.label(egui::RichText::new(count_label).small().weak());
            });
            if let Some(error) = view.error {
                ui.label(egui::RichText::new(error).small().color(ui.visuals().error_fg_color));
            }
            ui.separator();
            if !view.hits.is_empty() {
                let height = (ctx.content_rect().height() - 250.0).clamp(140.0, 720.0);
                egui::ScrollArea::vertical()
                    .max_height(height)
                    // The popover remembers the height it had without results; without this the
                    // list stayed one row high.
                    .min_scrolled_height(height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let shown = egui::Id::unique("mdview_search_selected");
                        let moved = ui.data(|data| data.get_temp::<usize>(shown)) != Some(view.selected);
                        ui.data_mut(|data| data.insert_temp(shown, view.selected));
                        for (index, hit) in view.hits.iter().enumerate() {
                            let top = ui.cursor().min;
                            if let Some(group) = &hit.group {
                                ui.add_space(if index == 0 { 0.0 } else { 8.0 });
                                ui.label(egui::RichText::new(group).size(12.5).strong());
                                ui.add_space(2.0);
                            }
                            if hit_row(ui, hit, &query_text, index == view.selected) {
                                action = Some(SearchAction::Activate(index));
                            }
                            // Keep the row chosen with the arrow keys on screen.
                            if moved && index == view.selected {
                                ui.scroll_to_rect(egui::Rect::from_min_max(top, ui.min_rect().max), None);
                            }
                        }
                    });
            }
        },
    );
    action
}

fn show_panel(ctx: &egui::Context, position: egui::Pos2, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    egui::Area::new(egui::Id::unique("mdview_search"))
        .order(egui::Order::Foreground)
        .fixed_pos(position)
        .show(ctx, |ui| {
            crisol::popover_frame(ui).show(ui, |ui| {
                ui.set_width(width - 20.0);
                add(ui);
            });
        });
}

/// One result: the line number and the line, with the match emphasized.
fn hit_row(ui: &mut egui::Ui, hit: &mdview_ui::SearchHitView, query: &str, selected: bool) -> bool {
    const NUMBER: f32 = 40.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, selected, &hit.title));
    if !ui.is_rect_visible(rect) {
        return response.clicked();
    }
    let style = crisol::style::get(ui.ctx());
    let visuals = ui.visuals();
    if selected {
        ui.painter().rect_filled(rect, style.inner(), visuals.selection.bg_fill);
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, style.inner(), visuals.widgets.hovered.weak_bg_fill);
    }
    ui.painter().text(
        egui::pos2(rect.left() + NUMBER - 8.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        hit.line,
        style.font(11.5),
        visuals.weak_text_color(),
    );
    let text = egui::TextFormat::simple(style.font(12.5), visuals.text_color());
    let marked = egui::TextFormat {
        background: visuals.warn_fg_color.gamma_multiply(0.35),
        ..text.clone()
    };
    let mut job = egui::text::LayoutJob::default();
    let (before, found, after) = split_match(&hit.detail, query);
    job.append(&before, 0.0, text.clone());
    job.append(found, 0.0, marked);
    job.append(after, 0.0, text);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - NUMBER - 6.0);
    let galley = ui.painter().layout_job(job);
    let position = egui::pos2(rect.left() + NUMBER, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(position, galley, visuals.text_color());
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(&hit.detail)
        .clicked()
}

/// Split a line around its first match, ignoring case. A long start is shortened so the
/// match is visible in a narrow row.
fn split_match<'a>(line: &'a str, query: &str) -> (String, &'a str, &'a str) {
    const BEFORE: usize = 24;
    let query: Vec<char> = query.trim().chars().flat_map(char::to_lowercase).collect();
    let found = line.char_indices().find_map(|(start, _)| {
        let mut wanted = query.iter();
        let mut next = wanted.next()?;
        for (offset, character) in line[start..].char_indices() {
            for lower in character.to_lowercase() {
                if lower != *next {
                    return None;
                }
                match wanted.next() {
                    Some(character) => next = character,
                    None => return Some((start, start + offset + character.len_utf8())),
                }
            }
        }
        None
    });
    let Some((start, end)) = found else {
        return (line.to_owned(), "", "");
    };
    let count = line[..start].chars().count();
    let before = if count > BEFORE {
        let tail: String = line[..start].chars().skip(count - BEFORE).collect();
        format!("…{tail}")
    } else {
        line[..start].to_owned()
    };
    (before, &line[start..end], &line[end..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_match_is_found_in_any_case_and_kept_near_the_start() {
        assert_eq!(
            split_match("Open Level one", "level"),
            ("Open ".into(), "Level", " one")
        );
        assert_eq!(split_match("ÁRBOL y Ñandú", "ñan"), ("ÁRBOL y ".into(), "Ñan", "dú"));
        assert_eq!(split_match("nothing", "else"), ("nothing".into(), "", ""));
        assert_eq!(split_match("nothing", ""), ("nothing".into(), "", ""));
        let line = format!("{} needle", "x".repeat(80));
        let (before, found, _) = split_match(&line, "needle");
        assert_eq!((before.chars().count(), found), (25, "needle"));
    }

    #[test]
    fn results_show_their_line_and_the_match() {
        let translations = mdview_i18n::Translations::new();
        let lang = translations.lang(mdview_i18n::LanguagePreference::English);
        let hit = |group: Option<&str>, line, detail: &str| mdview_ui::SearchHitView {
            title: format!("notes.md:{line}"),
            line,
            detail: detail.to_owned(),
            group: group.map(str::to_owned),
        };
        let hits = [
            hit(Some("notes.md"), 3, "Open the showcase"),
            hit(
                None,
                120,
                "A line long enough to be cut before it reaches the Showcase word",
            ),
        ];
        let mut query = "showcase".to_owned();
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(560.0, 420.0))
            .with_context_setup(|ctx| mdview_theme::apply_id(ctx, mdview_theme::ThemeId::GithubLight))
            .build_ui(move |ui| {
                let view = SearchView {
                    translations: &translations,
                    lang,
                    scope: SearchScope::Workspace,
                    query: &mut query,
                    focus: false,
                    hits: &hits,
                    selected: 1,
                    running: false,
                    error: None,
                };
                show_search(ui.ctx(), view);
            });
        harness.run();
        harness.snapshot("search-panel");
    }
}
