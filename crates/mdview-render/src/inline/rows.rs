//! Split inline runs into wrapped text rows and standalone block images.
//!
//! Large images inside a paragraph (for example Obsidian `![[Pasted image ...]]`
//! screenshots inside a list item) must not inflate the wrapped row height of
//! preceding text lines. Small inline images (such as CI badges) stay on the
//! text baseline with `Align::Max`.

use crisol::egui::{self, Ui};
use mdview_theme::Theme;

use super::{InlineStyle, Segment, image, line_height, math, show_segment};
use crate::{MediaContext, PreviewOutput};

enum Row<'a> {
    Inline(&'a [Segment]),
    BlockImage(&'a Segment),
}

fn is_block_image(segment: &Segment, max_width: f32, body_row: f32, style: &InlineStyle<'_>) -> bool {
    if !segment.image {
        return false;
    }
    let Some(source) = &segment.image_source else {
        return false;
    };
    if segment.after_break && segment.link.is_none() {
        return true;
    }
    let Some((natural_width, natural_height)) = style.media_sizes.get(&source.destination) else {
        return false;
    };
    let size = image::display_size(
        egui::vec2(*natural_width, *natural_height),
        segment.image_size,
        max_width,
    );
    size.y > body_row * 4.5 || size.x > max_width * 0.6
}

fn split_rows<'a>(segments: &'a [Segment], max_width: f32, body_row: f32, style: &InlineStyle<'_>) -> Vec<Row<'a>> {
    let mut rows = Vec::new();
    let mut start = 0;
    for (index, segment) in segments.iter().enumerate() {
        if is_block_image(segment, max_width, body_row, style) {
            if start < index {
                rows.push(Row::Inline(&segments[start..index]));
            }
            rows.push(Row::BlockImage(segment));
            start = index + 1;
        }
    }
    if start < segments.len() {
        rows.push(Row::Inline(&segments[start..]));
    }
    rows
}

fn is_whitespace_only(segments: &[Segment]) -> bool {
    segments
        .iter()
        .all(|segment| !segment.image && !segment.math && segment.footnote.is_none() && segment.text.trim().is_empty())
}

pub(super) fn show_rows(
    ui: &mut Ui,
    segments: &[Segment],
    theme: &Theme,
    output: &mut PreviewOutput,
    mut media: Option<&mut MediaContext<'_>>,
    style: &InlineStyle<'_>,
    search: Option<&str>,
) -> Option<f32> {
    let body_row = line_height(style.typography);
    let max_width = ui.max_rect().width().max(32.0);
    let has_block = segments
        .iter()
        .any(|segment| is_block_image(segment, max_width, body_row, style));
    if !has_block {
        return show_inline_row(ui, segments, theme, output, media, style, search, body_row);
    }
    let rows = split_rows(segments, max_width, body_row, style);
    let mut first = None;
    let mut painted_any = false;
    for row in rows {
        match row {
            Row::Inline(slice) => {
                if is_whitespace_only(slice) {
                    continue;
                }
                if painted_any {
                    ui.add_space(6.0);
                }
                let center = show_inline_row(ui, slice, theme, output, media.as_deref_mut(), style, search, body_row);
                if first.is_none() {
                    first = center;
                }
                painted_any = true;
            }
            Row::BlockImage(segment) => {
                if painted_any {
                    ui.add_space(6.0);
                }
                let before = ui.cursor().min;
                image::show_image(
                    ui,
                    segment,
                    theme,
                    output,
                    media.as_deref_mut(),
                    style.typography,
                    style.media_sizes,
                );
                if first.is_none() {
                    let rect = egui::Rect::from_min_max(before, ui.min_rect().max);
                    first = Some(rect.center().y);
                }
                painted_any = true;
            }
        }
    }
    first
}

#[allow(clippy::too_many_arguments)]
fn show_inline_row(
    ui: &mut Ui,
    segments: &[Segment],
    theme: &Theme,
    output: &mut PreviewOutput,
    mut media: Option<&mut MediaContext<'_>>,
    style: &InlineStyle<'_>,
    search: Option<&str>,
    body_row: f32,
) -> Option<f32> {
    let layout = if segments.iter().any(|segment| segment.image) {
        egui::Layout::left_to_right(egui::Align::Max).with_main_wrap(true)
    } else {
        egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true)
    };
    let space = ui
        .painter()
        .layout_no_wrap(
            " ".to_owned(),
            mdview_theme::ReadingFace::Regular.font(style.typography.body),
            theme.text,
        )
        .size()
        .x;
    let width = ui.available_size_before_wrap().x + space;
    let descent = body_row - math::text_baseline(ui, style.typography);
    let image_row = segments
        .iter()
        .filter_map(|segment| {
            let source = segment.image_source.as_ref()?;
            let (natural_width, natural_height) = style.media_sizes.get(&source.destination)?;
            let size = image::display_size(
                egui::vec2(*natural_width, *natural_height),
                segment.image_size,
                ui.max_rect().width().max(32.0),
            );
            Some(size.y + descent)
        })
        .fold(body_row, f32::max);
    let initial = egui::vec2(width, image_row);
    ui.allocate_ui_with_layout(initial, layout, |ui| {
        let mut first = None;
        for (index, segment) in segments.iter().enumerate() {
            let next = media.as_deref_mut();
            let glue = match segments.get(index + 1) {
                Some(following) if (segment.monospace || segment.keyboard) && !following.monospace => {
                    let prefix: String = following
                        .text
                        .chars()
                        .take_while(|character| !character.is_whitespace())
                        .collect();
                    if prefix.is_empty() {
                        0.0
                    } else {
                        ui.painter()
                            .layout_no_wrap(
                                prefix,
                                mdview_theme::ReadingFace::Regular.font(style.typography.body),
                                theme.text,
                            )
                            .size()
                            .x
                    }
                }
                _ => 0.0,
            };
            let rect = show_segment(ui, segment, theme, output, next, style, (search, glue));
            if first.is_none()
                && let Some(rect) = rect
            {
                let center = if rect.height() > body_row * 1.5 && !segment.math && !segment.image {
                    rect.top() + body_row * 0.5
                } else {
                    rect.center().y
                };
                first = Some(center);
            }
        }
        first
    })
    .inner
}
