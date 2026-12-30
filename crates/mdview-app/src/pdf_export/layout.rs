//! Inline run flattening and line-wrapping helpers for PDF export.

use mdview_markdown::Inline;

use super::writer::PdfFont;

pub(super) const TEXT_COLOR: (f32, f32, f32) = (0.12, 0.14, 0.16);
pub(super) const MUTED_COLOR: (f32, f32, f32) = (0.38, 0.42, 0.47);
pub(super) const LINK_COLOR: (f32, f32, f32) = (0.04, 0.41, 0.85);

#[derive(Clone)]
pub(super) struct SpanRun {
    pub(super) text: String,
    pub(super) font: PdfFont,
    pub(super) color: (f32, f32, f32),
    pub(super) is_image: Option<(String, String)>,
}

pub(super) fn flatten_inlines(inlines: &[Inline], bold: bool, italic: bool) -> Vec<SpanRun> {
    let mut out = Vec::new();
    let pick_font = |b: bool, i: bool| match (b, i) {
        (true, true) => PdfFont::BoldItalic,
        (true, false) => PdfFont::Bold,
        (false, true) => PdfFont::Italic,
        (false, false) => PdfFont::Regular,
    };
    for inline in inlines {
        match inline {
            Inline::Text(text) => out.push(SpanRun {
                text: text.clone(),
                font: pick_font(bold, italic),
                color: TEXT_COLOR,
                is_image: None,
            }),
            Inline::Code(code) => out.push(SpanRun {
                text: code.clone(),
                font: if bold { PdfFont::MonoBold } else { PdfFont::Mono },
                color: TEXT_COLOR,
                is_image: None,
            }),
            Inline::Strong(children) => out.extend(flatten_inlines(children, true, italic)),
            Inline::Emphasis(children) => out.extend(flatten_inlines(children, bold, true)),
            Inline::Strikethrough(children) => out.extend(flatten_inlines(children, bold, italic)),
            Inline::Link { children, .. } => {
                for mut run in flatten_inlines(children, bold, italic) {
                    run.color = LINK_COLOR;
                    out.push(run);
                }
            }
            Inline::Image { source, alt, .. } => out.push(SpanRun {
                text: String::new(),
                font: PdfFont::Regular,
                color: MUTED_COLOR,
                is_image: Some((source.clone(), alt.clone())),
            }),
            Inline::Math { tex, .. } => out.push(SpanRun {
                text: tex.clone(),
                font: PdfFont::Mono,
                color: TEXT_COLOR,
                is_image: None,
            }),
            Inline::FootnoteReference(label) => out.push(SpanRun {
                text: format!("[^{label}]"),
                font: PdfFont::Regular,
                color: LINK_COLOR,
                is_image: None,
            }),
            Inline::SoftBreak => out.push(SpanRun {
                text: " ".to_owned(),
                font: pick_font(bold, italic),
                color: TEXT_COLOR,
                is_image: None,
            }),
            Inline::HardBreak => out.push(SpanRun {
                text: "\n".to_owned(),
                font: pick_font(bold, italic),
                color: TEXT_COLOR,
                is_image: None,
            }),
            Inline::Html(_) => {}
        }
    }
    out
}

pub(super) fn split_words(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_space = false;
    for ch in text.chars() {
        if ch == '\n' {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            tokens.push("\n".to_owned());
            in_space = false;
        } else if ch.is_whitespace() {
            if !current.is_empty() && !in_space {
                tokens.push(std::mem::take(&mut current));
            }
            current.push(' ');
            in_space = true;
        } else {
            if !current.is_empty() && in_space {
                tokens.push(std::mem::take(&mut current));
            }
            current.push(ch);
            in_space = false;
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

pub(super) fn wrap_code_lines(text: &str, max_width: f32, size: f32) -> Vec<String> {
    let max_chars = (max_width / (0.60 * size)).floor().max(20.0) as usize;
    let mut out = Vec::new();
    for raw in text.lines() {
        if raw.chars().count() <= max_chars {
            out.push(raw.to_owned());
            continue;
        }
        let mut buf = String::new();
        for ch in raw.chars() {
            buf.push(ch);
            if buf.chars().count() >= max_chars {
                out.push(std::mem::take(&mut buf));
            }
        }
        if !buf.is_empty() {
            out.push(buf);
        }
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

pub(super) fn truncate(text: &str, max_width: f32, size: f32) -> String {
    if PdfFont::Regular.text_width(text, size) <= max_width {
        return text.to_owned();
    }
    let mut out = String::new();
    for ch in text.chars() {
        if PdfFont::Regular.text_width(&format!("{out}{ch}…"), size) > max_width {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}
