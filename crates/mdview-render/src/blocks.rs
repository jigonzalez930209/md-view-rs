//! Block painting for the Markdown preview.

use crisol::egui;
use std::path::PathBuf;

use crisol::egui::{Align, Align2, Color32, FontId, Label, Layout, RichText, TextFormat, Ui};
mod code;
mod footnote;
mod html;
mod list;
mod octicon;
mod quote;
mod table;

pub(crate) use footnote::{Footnotes, block_anchors, footnote_numbers};

use mdview_markdown::{Block, BlockKind, ListItem, QuoteKind};
use mdview_media::MediaKind;
use mdview_syntax::Highlighter;
use mdview_theme::Theme;

use crate::PreviewOutput;
use crate::inline::show_inlines;
use crate::{MediaContext, MediaLightbox, MediaState};

/// Shared painting state.
pub(crate) struct BlockCtx<'a> {
    pub theme: &'a Theme,
    pub light: bool,
    pub highlighter: &'a Highlighter,
    pub output: &'a mut PreviewOutput,
    pub typography: mdview_theme::ReadingTypography,
    pub media_sizes: &'a std::collections::HashMap<String, (f32, f32)>,
    pub search: Option<&'a str>,
    pub list: ListState,
    /// Footnote numbers by label, in order of first reference.
    pub footnotes: &'a Footnotes,
}

/// List layout state shared by nested blocks.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ListState {
    /// Nesting depth of the list being painted; selects the bullet and number style.
    pub depth: usize,
    /// When set, the next paragraph records its first text row center in `first_line`.
    pub capture_first_line: bool,
    /// Vertical center of the first text row of the last captured paragraph.
    pub first_line: Option<f32>,
}

impl BlockCtx<'_> {
    /// A nested context that shares the output, for containers that change the
    /// theme or typography of their children.
    pub(crate) fn reborrow(&mut self) -> BlockCtx<'_> {
        BlockCtx {
            theme: self.theme,
            light: self.light,
            highlighter: self.highlighter,
            output: &mut *self.output,
            typography: self.typography,
            media_sizes: self.media_sizes,
            search: self.search,
            list: ListState {
                depth: self.list.depth,
                ..ListState::default()
            },
            footnotes: self.footnotes,
        }
    }
}

pub(crate) fn heading_size(level: u8, base: f32) -> f32 {
    // GitHub: h1 2em, h2 1.5em, h3 1.25em, h4 1em, h5 0.875em, h6 0.85em. The
    // heading setting is the h1 size, so every level keeps GitHub's ratio to h1.
    let factor = match level {
        1 => 1.0,
        2 => 0.75,
        3 => 0.625,
        4 => 0.5,
        5 => 0.4375,
        _ => 0.425,
    };
    (base * factor).max(12.0)
}

pub(crate) fn show_blocks(
    ui: &mut Ui,
    blocks: &[Block],
    ctx: &mut BlockCtx<'_>,
    media: &mut Option<&mut MediaContext<'_>>,
) {
    let gap = block_gap(ctx.typography);
    show_blocks_spacing(ui, blocks, ctx, media, gap);
}

/// Space after a block: GitHub uses a 16 px margin at a 16 px body, one em.
pub(crate) fn block_gap(typography: mdview_theme::ReadingTypography) -> f32 {
    typography.body.round()
}

/// Space after a top-level block. HTML whose last element is a container such as
/// `<div>` has no bottom margin on GitHub (only `<p>`, headings, and lists do).
pub(crate) fn gap_after(kind: &BlockKind, typography: mdview_theme::ReadingTypography) -> f32 {
    match kind {
        BlockKind::Html(html) if crate::html::ends_without_margin(html) => 0.0,
        _ => block_gap(typography),
    }
}

pub(crate) fn show_blocks_spacing(
    ui: &mut Ui,
    blocks: &[Block],
    ctx: &mut BlockCtx<'_>,
    media: &mut Option<&mut MediaContext<'_>>,
    gap: f32,
) {
    for (index, block) in blocks.iter().enumerate() {
        show_block(ui, block, ctx, media);
        if index + 1 < blocks.len() {
            ui.add_space(gap);
        }
    }
}

pub(crate) fn show_block(
    ui: &mut Ui,
    block: &Block,
    ctx: &mut BlockCtx<'_>,
    media: &mut Option<&mut MediaContext<'_>>,
) {
    let capture = std::mem::take(&mut ctx.list.capture_first_line);
    match &block.kind {
        BlockKind::Paragraph(inlines) => {
            let first = show_inlines(
                ui,
                inlines,
                ctx.theme,
                ctx.output,
                media.as_mut().map(|context| &mut **context),
                &crate::inline::InlineStyle {
                    typography: ctx.typography,
                    media_sizes: ctx.media_sizes,
                    footnotes: &ctx.footnotes.numbers,
                },
                ctx.search,
            );
            if capture {
                ctx.list.first_line = first;
            }
        }
        BlockKind::Heading { level, anchor, inlines } => {
            let _ = anchor;
            show_heading(ui, *level, inlines, ctx);
        }
        BlockKind::Code { language, text, math } => {
            code::show_code(ui, language.as_deref(), text, *math, ctx, media);
        }
        BlockKind::Html(html) => html::show_html(ui, html, ctx, media),
        BlockKind::Details { summary, open, blocks } => {
            html::show_details(ui, block.id, summary, *open, blocks, ctx, media);
        }
        BlockKind::BlockQuote { kind, blocks } => quote::show_quote(ui, *kind, blocks, ctx, media),
        BlockKind::List {
            ordered,
            start,
            items,
            loose,
        } => {
            list::show_list(ui, (*ordered, *start, *loose), items, ctx, media);
        }
        BlockKind::Table { alignments, head, rows } => table::show_table(ui, alignments, head, rows, ctx, media),
        BlockKind::Rule => {
            // GitHub: a 0.25em bar in the border color with 24 px of space around it.
            let body = ctx.typography.body;
            let height = (body * 0.25).round().max(2.0);
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), body * 0.5 + height + body * 0.5),
                egui::Sense::hover(),
            );
            let bar = egui::Rect::from_center_size(rect.center(), egui::vec2(rect.width(), height));
            ui.painter().rect_filled(bar, 0.0, ctx.theme.border);
        }
        BlockKind::FootnoteDefinition { label, blocks } => footnote::show_footnote(ui, label, blocks, ctx, media),
    }
}

/// A heading with GitHub's 24 px top margin, 1.25 line height, and the bottom rule
/// under h1 and h2.
fn show_heading(ui: &mut Ui, level: u8, inlines: &[mdview_markdown::Inline], ctx: &mut BlockCtx<'_>) {
    show_heading_aligned(ui, level, inlines, ctx, Align::Min);
}

/// A heading aligned like an HTML `<hN align="...">`.
pub(super) fn show_heading_aligned(
    ui: &mut Ui,
    level: u8,
    inlines: &[mdview_markdown::Inline],
    ctx: &mut BlockCtx<'_>,
    align: Align,
) {
    let size = heading_size(level, ctx.typography.headings);
    let body = ctx.typography.body;
    let color = if level >= 6 {
        ctx.theme.text_muted
    } else {
        ctx.theme.text
    };
    ui.add_space((body * 0.5).round());
    let line = (size * 1.25).round();
    // Inline styles survive in headings, as on GitHub: code is an 85% monospace
    // chip, links take the link color, and emphasis uses the italic face.
    let mut job = egui::text::LayoutJob::default();
    for segment in crate::inline::segments(inlines) {
        let font_id = if segment.monospace || segment.keyboard {
            FontId::monospace((size * 0.85).round())
        } else if segment.strong {
            mdview_theme::ReadingFace::from_style(true, segment.emphasis).font(size)
        } else if segment.emphasis {
            mdview_theme::ReadingFace::Italic.font(size)
        } else {
            mdview_theme::ReadingFace::SemiBold.font(size)
        };
        let runs = match ctx.search {
            Some(query) => crate::highlight::highlight_runs(&segment.text, query),
            None => vec![(segment.text.clone(), false)],
        };
        for (run, matched) in runs {
            job.append(
                &run,
                0.0,
                TextFormat {
                    font_id: font_id.clone(),
                    color: if segment.link.is_some() { ctx.theme.link } else { color },
                    // Code keeps its glyph-height box so its chip does not fill the line.
                    line_height: (!(segment.monospace || segment.keyboard)).then_some(line),
                    background: if matched {
                        ctx.theme.selection
                    } else if segment.monospace || segment.keyboard {
                        ctx.theme.table_header
                    } else {
                        Color32::TRANSPARENT
                    },
                    strikethrough: if segment.strike {
                        egui::Stroke::new(1.0, color)
                    } else {
                        egui::Stroke::NONE
                    },
                    underline: if segment.underline {
                        egui::Stroke::new(1.0, color)
                    } else {
                        egui::Stroke::NONE
                    },
                    ..Default::default()
                },
            );
        }
    }
    ui.with_layout(Layout::top_down(align), |ui| {
        ui.add(Label::new(job).selectable(true));
    });
    // As in paragraphs, inline code's own baseline-aligned line box makes the
    // heading line taller on GitHub (measured: 7 px at a 32 px h1).
    if crate::inline::segments(inlines)
        .iter()
        .any(|segment| segment.monospace || segment.keyboard)
    {
        ui.add_space((size * 0.22).round());
    }
    if level <= 2 {
        ui.add_space((size * 0.3).round());
        let (rule, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().rect_filled(rule, 0.0, ctx.theme.border);
    }
}
