//! Obsidian-style embedded image syntax (`![[image.png]]`, `![[image.png|300]]`,
//! `![[image.png|300x200]]`, `![[image.png|alt text]]`).

use crate::ast::{Inline, Link, LinkKind, Span};
use crate::parse::classify;

const IMAGE_EXTENSIONS: &[&str] = &[
    "png", "apng", "jpg", "jpeg", "jfif", "gif", "webp", "bmp", "dib", "tif", "tiff", "svg", "ico", "cur", "tga",
    "hdr", "exr", "pbm", "pgm", "ppm", "pnm", "pam", "qoi", "ff", "farbfeld", "jxl",
];

/// Expand Obsidian image embeds found inside contiguous `Inline::Text` runs.
///
/// Adjacent text nodes are coalesced before scanning because `pulldown-cmark`
/// commonly splits punctuation (`!`, `[`, `]`) into separate text events.
/// Non-image embeds (such as `![[Other Note]]`) are left untouched.
pub(crate) fn expand_embeds(inlines: Vec<Inline>, span: Span, links: &mut Vec<Link>) -> Vec<Inline> {
    if inlines.is_empty() {
        return inlines;
    }
    let mut out = Vec::with_capacity(inlines.len());
    let mut text_buf = String::new();

    for inline in inlines {
        match inline {
            Inline::Text(chunk) => text_buf.push_str(&chunk),
            other => {
                if !text_buf.is_empty() {
                    flush_text(&mut text_buf, span, links, &mut out);
                }
                out.push(other);
            }
        }
    }
    if !text_buf.is_empty() {
        flush_text(&mut text_buf, span, links, &mut out);
    }
    out
}

fn flush_text(buf: &mut String, span: Span, links: &mut Vec<Link>, out: &mut Vec<Inline>) {
    let text = std::mem::take(buf);
    if !text.contains("![[") {
        out.push(Inline::Text(text));
        return;
    }
    let mut rest = text.as_str();
    let mut literal = String::new();

    while let Some(open) = rest.find("![[") {
        literal.push_str(&rest[..open]);
        let after_open = &rest[open + 3..];
        let Some(close) = after_open.find("]]") else {
            literal.push_str(&rest[open..]);
            rest = "";
            break;
        };
        let inner = &after_open[..close];
        if let Some(image) = parse_embed(inner) {
            if !literal.is_empty() {
                out.push(Inline::Text(std::mem::take(&mut literal)));
            }
            links.push(Link {
                destination: image.source.clone(),
                title: None,
                label: image.alt.clone(),
                span,
                kind: image.kind,
            });
            out.push(Inline::Image {
                source: image.source,
                title: None,
                alt: image.alt,
                kind: image.kind,
                width: image.width,
                height: image.height,
            });
        } else {
            literal.push_str(&rest[open..open + 3 + close + 2]);
        }
        rest = &after_open[close + 2..];
    }
    literal.push_str(rest);
    if !literal.is_empty() {
        out.push(Inline::Text(literal));
    }
}

struct ParsedEmbed {
    source: String,
    alt: String,
    kind: LinkKind,
    width: Option<u32>,
    height: Option<u32>,
}

fn parse_embed(inner: &str) -> Option<ParsedEmbed> {
    if inner.is_empty() || inner.contains('\n') || inner.contains('\r') {
        return None;
    }
    let mut parts = inner.split('|');
    let raw_target = parts.next()?.trim();
    if raw_target.is_empty() {
        return None;
    }
    // Strip optional Obsidian fragments such as `#center` or `#invert`.
    let source = match raw_target.split_once('#') {
        Some((path, _)) => path.trim(),
        None => raw_target,
    };
    if !has_image_extension(source) {
        return None;
    }
    let mut width = None;
    let mut height = None;
    let mut alt = None;
    for part in parts {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((w, h)) = parse_dimensions(trimmed) {
            width = Some(w);
            height = h;
        } else if alt.is_none() {
            alt = Some(trimmed.to_owned());
        }
    }
    let alt = alt.unwrap_or_else(|| source.to_owned());
    let kind = classify(source);
    Some(ParsedEmbed {
        source: source.to_owned(),
        alt,
        kind,
        width,
        height,
    })
}

fn has_image_extension(path: &str) -> bool {
    let Some((_, ext)) = path.rsplit_once('.') else {
        return false;
    };
    let lower = ext.to_ascii_lowercase();
    IMAGE_EXTENSIONS.contains(&lower.as_str())
}

fn parse_dimensions(value: &str) -> Option<(u32, Option<u32>)> {
    if let Ok(width) = value.parse::<u32>() {
        return (width > 0).then_some((width, None));
    }
    let (w, h) = value.split_once(['x', 'X'])?;
    let width = w.parse::<u32>().ok()?;
    let height = h.parse::<u32>().ok()?;
    (width > 0 && height > 0).then_some((width, Some(height)))
}

#[cfg(test)]
mod tests {
    use crate::ast::{BlockKind, Inline, LinkKind};
    use crate::parse;

    #[test]
    fn parses_obsidian_pasted_image_with_spaces() {
        let doc = parse("- Item text.\n  ![[Pasted image 20261230013033.png]]");
        let Some(BlockKind::List { items, .. }) = doc.blocks.first().map(|block| &block.kind) else {
            return;
        };
        let Some(BlockKind::Paragraph(inlines)) = items[0].blocks.first().map(|block| &block.kind) else {
            return;
        };
        let found = inlines.iter().find_map(|inline| match inline {
            Inline::Image {
                source,
                alt,
                kind,
                width,
                height,
                ..
            } => Some((source.as_str(), alt.as_str(), *kind, *width, *height)),
            _ => None,
        });
        assert_eq!(
            found,
            Some((
                "Pasted image 20261230013033.png",
                "Pasted image 20261230013033.png",
                LinkKind::LocalFile,
                None,
                None
            ))
        );
        assert_eq!(doc.links.len(), 1);
        assert_eq!(doc.links[0].destination, "Pasted image 20261230013033.png");
    }

    #[test]
    fn parses_obsidian_dimensions_and_alt_text() {
        let doc = parse("![[shots/demo.webp|Diagram|400x200]]");
        let Some(BlockKind::Paragraph(inlines)) = doc.blocks.first().map(|block| &block.kind) else {
            return;
        };
        assert_eq!(
            inlines.first(),
            Some(&Inline::Image {
                source: "shots/demo.webp".to_owned(),
                title: None,
                alt: "Diagram".to_owned(),
                kind: LinkKind::LocalFile,
                width: Some(400),
                height: Some(200),
            })
        );
    }

    #[test]
    fn leaves_code_spans_and_non_image_embeds_alone() {
        let doc = parse("`![[code.png]]` and ![[Other Note]]");
        let Some(BlockKind::Paragraph(inlines)) = doc.blocks.first().map(|block| &block.kind) else {
            return;
        };
        assert!(!inlines.iter().any(|inline| matches!(inline, Inline::Image { .. })));
        assert!(doc.links.is_empty());
    }
}
