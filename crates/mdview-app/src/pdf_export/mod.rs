//! Pure-Rust Markdown-to-PDF export and printing.

mod layout;
mod writer;

use std::path::Path;

use mdview_markdown::{Block, BlockKind, Inline, QuoteKind};
use mdview_media::MediaRequest;

use layout::{LINK_COLOR, MUTED_COLOR, SpanRun, TEXT_COLOR, flatten_inlines, split_words, truncate, wrap_code_lines};
use writer::{CONTENT_WIDTH, MARGIN_BOTTOM, MARGIN_TOP, MARGIN_X, PAGE_HEIGHT, PdfFont, PdfWriter};

const CODE_BG: (f32, f32, f32) = (0.95, 0.96, 0.97);
const RULE_COLOR: (f32, f32, f32) = (0.82, 0.85, 0.88);
const QUOTE_BAR: (f32, f32, f32) = (0.75, 0.78, 0.82);

/// Render a Markdown document (including local and Obsidian embedded images) to PDF bytes.
pub(crate) fn render_markdown_pdf(markdown: &str, base_dir: Option<&Path>) -> Vec<u8> {
    let document = mdview_markdown::parse(markdown);
    let mut renderer = PdfRenderer {
        writer: PdfWriter::new(),
        y: MARGIN_TOP,
        base_dir,
    };
    for block in &document.blocks {
        renderer.render_block(block, 0.0, CONTENT_WIDTH);
    }
    renderer.writer.finish()
}

struct PdfRenderer<'a> {
    writer: PdfWriter,
    y: f32,
    base_dir: Option<&'a Path>,
}

impl PdfRenderer<'_> {
    fn ensure_space(&mut self, needed: f32) {
        if self.y + needed > PAGE_HEIGHT - MARGIN_BOTTOM {
            self.writer.new_page();
            self.y = MARGIN_TOP;
        }
    }

    fn render_block(&mut self, block: &Block, indent: f32, max_width: f32) {
        let x = MARGIN_X + indent;
        match &block.kind {
            BlockKind::Heading { level, inlines, .. } => {
                let size = match level {
                    1 => 20.0,
                    2 => 16.0,
                    3 => 13.5,
                    4 => 12.0,
                    _ => 10.5,
                };
                self.y += if *level <= 2 { 10.0 } else { 7.0 };
                self.ensure_space(size * 1.4);
                let text = mdview_markdown::plain_text(inlines);
                self.draw_wrapped_text(&text, x, max_width, PdfFont::Bold, size, TEXT_COLOR);
                if *level <= 2 {
                    self.y += 3.0;
                    self.writer
                        .stroke_line(x, self.y, x + max_width, self.y, 0.75, RULE_COLOR);
                    self.y += 5.0;
                } else {
                    self.y += 3.0;
                }
            }
            BlockKind::Paragraph(inlines) => {
                let runs = flatten_inlines(inlines, false, false);
                self.draw_runs(&runs, x, max_width, 10.5, 15.0);
                self.y += 7.0;
            }
            BlockKind::List {
                ordered,
                start,
                items,
                loose,
            } => {
                for (idx, item) in items.iter().enumerate() {
                    let marker = match item.task {
                        Some(true) => "[x]".to_owned(),
                        Some(false) => "[ ]".to_owned(),
                        None if *ordered => format!("{}.", start + idx as u64),
                        None => "\u{2022}".to_owned(),
                    };
                    let marker_width = 18.0;
                    self.ensure_space(15.0);
                    self.writer
                        .draw_text(x + 2.0, self.y + 11.0, &marker, PdfFont::Regular, 10.0, MUTED_COLOR);
                    let child_indent = indent + marker_width;
                    let child_width = (max_width - marker_width).max(80.0);
                    let start_y = self.y;
                    for child in &item.blocks {
                        self.render_block(child, child_indent, child_width);
                    }
                    if !loose && self.y > start_y + 7.0 {
                        self.y -= 4.0;
                    }
                }
                self.y += 3.0;
            }
            BlockKind::Code { text, .. } => {
                let size = 8.5;
                let line_height = 12.0;
                let padding = 6.0;
                let lines = wrap_code_lines(text, max_width - padding * 2.0, size);
                for chunk in lines.chunks(50) {
                    let height = chunk.len() as f32 * line_height + padding * 2.0;
                    self.ensure_space(height.min(PAGE_HEIGHT - MARGIN_TOP - MARGIN_BOTTOM));
                    self.writer.fill_rect(x, self.y, max_width, height, CODE_BG);
                    let mut ly = self.y + padding + size;
                    for line in chunk {
                        if ly > PAGE_HEIGHT - MARGIN_BOTTOM {
                            self.writer.new_page();
                            self.y = MARGIN_TOP;
                            ly = self.y + padding + size;
                        }
                        self.writer
                            .draw_text(x + padding, ly, line, PdfFont::Mono, size, TEXT_COLOR);
                        ly += line_height;
                    }
                    self.y = ly + padding - size;
                }
                self.y += 6.0;
            }
            BlockKind::BlockQuote { kind, blocks } => {
                let bar_x = x + 2.0;
                let start_y = self.y;
                if *kind != QuoteKind::Quote
                    && let Some(title) = kind.alert_title()
                {
                    self.ensure_space(16.0);
                    self.writer
                        .draw_text(x + 12.0, self.y + 11.0, title, PdfFont::Bold, 10.0, LINK_COLOR);
                    self.y += 15.0;
                }
                for child in blocks {
                    self.render_block(child, indent + 12.0, (max_width - 12.0).max(80.0));
                }
                if self.y > start_y {
                    self.writer
                        .stroke_line(bar_x, start_y, bar_x, self.y - 4.0, 2.5, QUOTE_BAR);
                }
                self.y += 4.0;
            }
            BlockKind::Table { head, rows, .. } => {
                self.render_table(head, rows, x, max_width);
            }
            BlockKind::Rule => {
                self.y += 6.0;
                self.ensure_space(8.0);
                self.writer
                    .stroke_line(x, self.y, x + max_width, self.y, 0.75, RULE_COLOR);
                self.y += 8.0;
            }
            BlockKind::FootnoteDefinition { label, blocks } => {
                self.ensure_space(14.0);
                self.writer.draw_text(
                    x,
                    self.y + 10.0,
                    &format!("[^{label}]:"),
                    PdfFont::Bold,
                    9.0,
                    MUTED_COLOR,
                );
                self.y += 12.0;
                for child in blocks {
                    self.render_block(child, indent + 10.0, (max_width - 10.0).max(80.0));
                }
            }
            BlockKind::Details { summary, blocks, .. } => {
                self.ensure_space(15.0);
                self.draw_wrapped_text(summary, x, max_width, PdfFont::Bold, 10.0, MUTED_COLOR);
                self.y += 3.0;
                for child in blocks {
                    self.render_block(child, indent + 10.0, (max_width - 10.0).max(80.0));
                }
            }
            BlockKind::Html(_) => {}
        }
    }

    fn render_table(&mut self, head: &[Vec<Inline>], rows: &[Vec<Vec<Inline>>], x: f32, max_width: f32) {
        let cols = head.len().max(rows.iter().map(Vec::len).max().unwrap_or(0)).max(1);
        let col_width = max_width / cols as f32;
        let row_height = 18.0;
        self.ensure_space(row_height * 2.0);
        if !head.is_empty() {
            self.writer.fill_rect(x, self.y, max_width, row_height, CODE_BG);
            for (c, cell) in head.iter().enumerate() {
                let text = mdview_markdown::plain_text(cell);
                let cx = x + c as f32 * col_width + 4.0;
                self.writer.draw_text(
                    cx,
                    self.y + 12.5,
                    &truncate(&text, col_width - 8.0, 9.0),
                    PdfFont::Bold,
                    9.0,
                    TEXT_COLOR,
                );
            }
            self.writer.stroke_line(
                x,
                self.y + row_height,
                x + max_width,
                self.y + row_height,
                0.75,
                RULE_COLOR,
            );
            self.y += row_height;
        }
        for row in rows {
            self.ensure_space(row_height);
            for (c, cell) in row.iter().enumerate() {
                let text = mdview_markdown::plain_text(cell);
                let cx = x + c as f32 * col_width + 4.0;
                self.writer.draw_text(
                    cx,
                    self.y + 12.5,
                    &truncate(&text, col_width - 8.0, 9.0),
                    PdfFont::Regular,
                    9.0,
                    TEXT_COLOR,
                );
            }
            self.writer.stroke_line(
                x,
                self.y + row_height,
                x + max_width,
                self.y + row_height,
                0.4,
                RULE_COLOR,
            );
            self.y += row_height;
        }
        self.y += 8.0;
    }

    fn draw_runs(&mut self, runs: &[SpanRun], x: f32, max_width: f32, size: f32, line_height: f32) {
        let mut cursor_x = x;
        let mut had_text_on_line = false;

        for run in runs {
            if let Some((source, alt)) = &run.is_image {
                if had_text_on_line {
                    self.y += line_height;
                    cursor_x = x;
                    had_text_on_line = false;
                }
                self.render_image(source, alt, x, max_width);
                continue;
            }
            for token in split_words(&run.text) {
                if token == "\n" {
                    self.y += line_height;
                    self.ensure_space(line_height);
                    cursor_x = x;
                    had_text_on_line = false;
                    continue;
                }
                let word_width = run.font.text_width(&token, size);
                if had_text_on_line && cursor_x + word_width > x + max_width && !token.trim().is_empty() {
                    self.y += line_height;
                    cursor_x = x;
                    had_text_on_line = false;
                    if token.trim().is_empty() {
                        continue;
                    }
                }
                self.ensure_space(line_height);
                self.writer
                    .draw_text(cursor_x, self.y + size, &token, run.font, size, run.color);
                cursor_x += word_width;
                had_text_on_line = true;
            }
        }
        if had_text_on_line {
            self.y += line_height;
        }
    }

    fn render_image(&mut self, source: &str, alt: &str, x: f32, max_width: f32) {
        let kind = mdview_media::image_kind_for_path(Path::new(source));
        let mut request = MediaRequest::new(kind, source);
        request.base = self.base_dir.map(Path::to_path_buf);
        request.max_width = 1_200;
        request.max_height = 1_200;
        request.dark = false;
        let Ok(raster) = request.load() else {
            self.ensure_space(16.0);
            self.writer.draw_text(
                x,
                self.y + 11.0,
                &format!("[Image: {alt}]"),
                PdfFont::Italic,
                9.5,
                MUTED_COLOR,
            );
            self.y += 16.0;
            return;
        };
        let mut rgb = Vec::with_capacity(raster.rgba.len() / 4 * 3);
        for px in raster.rgba.chunks_exact(4) {
            let a = px[3] as f32 / 255.0;
            let inv = 1.0 - a;
            rgb.push((px[0] as f32 * a + 255.0 * inv).round() as u8);
            rgb.push((px[1] as f32 * a + 255.0 * inv).round() as u8);
            rgb.push((px[2] as f32 * a + 255.0 * inv).round() as u8);
        }
        let max_h = (PAGE_HEIGHT - MARGIN_TOP - MARGIN_BOTTOM - 20.0).max(100.0);
        let scale = (max_width / raster.width as f32)
            .min(max_h / raster.height as f32)
            .min(0.75);
        let draw_w = (raster.width as f32 * scale).max(1.0);
        let draw_h = (raster.height as f32 * scale).max(1.0);
        self.ensure_space(draw_h + 6.0);
        let name = self.writer.add_image(raster.width, raster.height, rgb);
        self.writer.draw_image(&name, x, self.y + 2.0, draw_w, draw_h);
        self.y += draw_h + 8.0;
    }

    fn draw_wrapped_text(
        &mut self,
        text: &str,
        x: f32,
        max_width: f32,
        font: PdfFont,
        size: f32,
        color: (f32, f32, f32),
    ) {
        let line_height = size * 1.35;
        let mut line = String::new();
        for word in text.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && font.text_width(&candidate, size) > max_width {
                self.ensure_space(line_height);
                self.writer.draw_text(x, self.y + size, &line, font, size, color);
                self.y += line_height;
                line = word.to_owned();
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            self.ensure_space(line_height);
            self.writer.draw_text(x, self.y + size, &line, font, size, color);
            self.y += line_height;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::render_markdown_pdf;

    #[test]
    fn generates_valid_pdf_readable_by_hayro() {
        let md = "# QA Ferret\n\nTexto con acentos: áéíóúñ ¿¡\n\n- Uno\n- Dos\n\n```rust\nfn main() {}\n```\n";
        let bytes = render_markdown_pdf(md, None);
        assert!(bytes.starts_with(b"%PDF-1.4"));
        let doc = mdview_media::PdfDocument::open(bytes).expect("hayro should open generated pdf");
        assert_eq!(doc.page_count(), 1);
    }

    #[test]
    fn embeds_obsidian_image_in_pdf() {
        let dir = tempfile::tempdir().expect("tempdir");
        let img = image::RgbaImage::from_pixel(4, 3, image::Rgba([20, 120, 220, 255]));
        img.save(dir.path().join("Pasted image 1.png")).expect("save");
        let md = "# Shots\n\n![[Pasted image 1.png]]\n";
        let bytes = render_markdown_pdf(md, Some(dir.path()));
        let doc = mdview_media::PdfDocument::open(bytes).expect("hayro should open generated pdf with image");
        assert_eq!(doc.page_count(), 1);
        let raster = doc.render_page(0, 1.0).expect("render page 0");
        assert!(raster.is_consistent());
    }
}
