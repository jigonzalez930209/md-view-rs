//! Minimal pure-Rust PDF 1.4 writer with Type1 fonts, vector primitives, and RGB images.

/// US Letter page dimensions in PDF points (1/72 inch).
pub(crate) const PAGE_WIDTH: f32 = 612.0;
pub(crate) const PAGE_HEIGHT: f32 = 792.0;
pub(crate) const MARGIN_X: f32 = 54.0;
pub(crate) const MARGIN_TOP: f32 = 54.0;
pub(crate) const MARGIN_BOTTOM: f32 = 54.0;
pub(crate) const CONTENT_WIDTH: f32 = PAGE_WIDTH - MARGIN_X * 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PdfFont {
    Regular,
    Bold,
    Italic,
    BoldItalic,
    Mono,
    MonoBold,
}

impl PdfFont {
    fn resource(self) -> &'static str {
        match self {
            Self::Regular => "/F1",
            Self::Bold => "/F2",
            Self::Italic => "/F3",
            Self::BoldItalic => "/F4",
            Self::Mono => "/F5",
            Self::MonoBold => "/F6",
        }
    }

    fn base_font(self) -> &'static str {
        match self {
            Self::Regular => "Helvetica",
            Self::Bold => "Helvetica-Bold",
            Self::Italic => "Helvetica-Oblique",
            Self::BoldItalic => "Helvetica-BoldOblique",
            Self::Mono => "Courier",
            Self::MonoBold => "Courier-Bold",
        }
    }

    /// Approximate advance width for a character in em units.
    pub(crate) fn char_width_em(self, ch: char) -> f32 {
        match self {
            Self::Mono | Self::MonoBold => 0.60,
            _ => match ch {
                ' ' => 0.28,
                'i' | 'l' | '!' | '|' | '.' | ',' | ':' | ';' | '\'' | '`' => 0.25,
                'f' | 'j' | 'r' | 't' | '(' | ')' | '[' | ']' | '-' => 0.34,
                'm' | 'w' | 'M' | 'W' | '—' => 0.80,
                'A'..='Z' | 'Á' | 'É' | 'Í' | 'Ó' | 'Ú' | 'Ñ' | 'Ü' => 0.66,
                '0'..='9' => 0.56,
                _ => 0.52,
            },
        }
    }

    pub(crate) fn text_width(self, text: &str, size: f32) -> f32 {
        text.chars().map(|ch| self.char_width_em(ch)).sum::<f32>() * size
    }
}

pub(crate) struct ImageObject {
    pub(crate) name: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgb: Vec<u8>,
}

pub(crate) struct PdfPage {
    pub(crate) ops: Vec<u8>,
    pub(crate) images: Vec<String>,
}

pub(crate) struct PdfWriter {
    pub(crate) pages: Vec<PdfPage>,
    pub(crate) images: Vec<ImageObject>,
    current: Vec<u8>,
    current_images: Vec<String>,
}

impl PdfWriter {
    pub(crate) fn new() -> Self {
        Self {
            pages: Vec::new(),
            images: Vec::new(),
            current: Vec::new(),
            current_images: Vec::new(),
        }
    }

    pub(crate) fn new_page(&mut self) {
        if !self.current.is_empty() || !self.current_images.is_empty() {
            self.pages.push(PdfPage {
                ops: std::mem::take(&mut self.current),
                images: std::mem::take(&mut self.current_images),
            });
        }
    }

    pub(crate) fn set_fill_rgb(&mut self, r: f32, g: f32, b: f32) {
        push_fmt(&mut self.current, format_args!("{r:.3} {g:.3} {b:.3} rg\n"));
    }

    pub(crate) fn set_stroke_rgb(&mut self, r: f32, g: f32, b: f32) {
        push_fmt(&mut self.current, format_args!("{r:.3} {g:.3} {b:.3} RG\n"));
    }

    pub(crate) fn fill_rect(&mut self, x: f32, y_top: f32, w: f32, h: f32, rgb: (f32, f32, f32)) {
        let y = PAGE_HEIGHT - y_top - h;
        self.set_fill_rgb(rgb.0, rgb.1, rgb.2);
        push_fmt(&mut self.current, format_args!("{x:.2} {y:.2} {w:.2} {h:.2} re f\n"));
    }

    pub(crate) fn stroke_line(&mut self, x1: f32, y1_top: f32, x2: f32, y2_top: f32, width: f32, rgb: (f32, f32, f32)) {
        let y1 = PAGE_HEIGHT - y1_top;
        let y2 = PAGE_HEIGHT - y2_top;
        self.set_stroke_rgb(rgb.0, rgb.1, rgb.2);
        push_fmt(
            &mut self.current,
            format_args!("{width:.2} w {x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S\n"),
        );
    }

    pub(crate) fn draw_text(
        &mut self,
        x: f32,
        baseline_top: f32,
        text: &str,
        font: PdfFont,
        size: f32,
        rgb: (f32, f32, f32),
    ) {
        if text.is_empty() {
            return;
        }
        let y = PAGE_HEIGHT - baseline_top;
        self.set_fill_rgb(rgb.0, rgb.1, rgb.2);
        push_fmt(
            &mut self.current,
            format_args!("BT {} {size:.2} Tf {x:.2} {y:.2} Td (", font.resource()),
        );
        encode_pdf_string(text, &mut self.current);
        self.current.extend_from_slice(b") Tj ET\n");
    }

    pub(crate) fn add_image(&mut self, width: u32, height: u32, rgb: Vec<u8>) -> String {
        let index = self.images.len() + 1;
        let name = format!("Im{index}");
        self.images.push(ImageObject {
            name: name.clone(),
            width,
            height,
            rgb,
        });
        name
    }

    pub(crate) fn draw_image(&mut self, name: &str, x: f32, y_top: f32, w: f32, h: f32) {
        let y = PAGE_HEIGHT - y_top - h;
        if !self.current_images.iter().any(|existing| existing == name) {
            self.current_images.push(name.to_owned());
        }
        push_fmt(
            &mut self.current,
            format_args!("q {w:.2} 0 0 {h:.2} {x:.2} {y:.2} cm /{name} Do Q\n"),
        );
    }

    pub(crate) fn finish(mut self) -> Vec<u8> {
        if !self.current.is_empty() || !self.current_images.is_empty() || self.pages.is_empty() {
            self.pages.push(PdfPage {
                ops: std::mem::take(&mut self.current),
                images: std::mem::take(&mut self.current_images),
            });
        }

        let total_pages = self.pages.len();
        for (index, page) in self.pages.iter_mut().enumerate() {
            let label = format!("{} / {total_pages}", index + 1);
            let width = PdfFont::Regular.text_width(&label, 9.0);
            let x = (PAGE_WIDTH - width) * 0.5;
            let y = 28.0;
            push_fmt(
                &mut page.ops,
                format_args!("0.45 0.48 0.52 rg BT /F1 9.00 Tf {x:.2} {y:.2} Td ("),
            );
            encode_pdf_string(&label, &mut page.ops);
            page.ops.extend_from_slice(b") Tj ET\n");
        }

        // Object layout:
        // 1: Catalog
        // 2: Pages
        // 3..=8: Fonts F1..F6
        // 9..: Image XObjects
        // then per page: (content stream, page dict)
        let mut objects: Vec<Vec<u8>> = Vec::new();
        objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
        objects.push(Vec::new()); // placeholder for Pages dict

        let fonts = [
            PdfFont::Regular,
            PdfFont::Bold,
            PdfFont::Italic,
            PdfFont::BoldItalic,
            PdfFont::Mono,
            PdfFont::MonoBold,
        ];
        for font in fonts {
            objects.push(
                format!(
                    "<< /Type /Font /Subtype /Type1 /BaseFont /{} /Encoding /WinAnsiEncoding >>",
                    font.base_font()
                )
                .into_bytes(),
            );
        }

        let mut image_ids = std::collections::HashMap::new();
        for image in &self.images {
            let id = objects.len() + 1;
            image_ids.insert(image.name.clone(), id);
            let mut obj = format!(
                "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length {} >>\nstream\n",
                image.width,
                image.height,
                image.rgb.len()
            )
            .into_bytes();
            obj.extend_from_slice(&image.rgb);
            obj.extend_from_slice(b"\nendstream");
            objects.push(obj);
        }

        let mut kids = Vec::with_capacity(self.pages.len());
        for page in &self.pages {
            let content_id = objects.len() + 1;
            let mut stream_obj = format!("<< /Length {} >>\nstream\n", page.ops.len()).into_bytes();
            stream_obj.extend_from_slice(&page.ops);
            stream_obj.extend_from_slice(b"endstream");
            objects.push(stream_obj);

            let page_id = objects.len() + 1;
            kids.push(format!("{page_id} 0 R"));
            let xobjects = if page.images.is_empty() {
                String::new()
            } else {
                let entries = page
                    .images
                    .iter()
                    .filter_map(|name| image_ids.get(name).map(|id| format!("/{name} {id} 0 R")))
                    .collect::<Vec<_>>()
                    .join(" ");
                format!(" /XObject << {entries} >>")
            };
            objects.push(
                format!(
                    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH:.0} {PAGE_HEIGHT:.0}] \
                     /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R /F4 6 0 R /F5 7 0 R /F6 8 0 R >>{xobjects} >> \
                     /Contents {content_id} 0 R >>"
                )
                .into_bytes(),
            );
        }

        objects[1] = format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), kids.len()).into_bytes();

        let mut out = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
        let mut offsets = Vec::with_capacity(objects.len());
        for (index, body) in objects.iter().enumerate() {
            offsets.push(out.len());
            push_fmt(&mut out, format_args!("{} 0 obj\n", index + 1));
            out.extend_from_slice(body);
            out.extend_from_slice(b"\nendobj\n");
        }
        let xref_offset = out.len();
        push_fmt(&mut out, format_args!("xref\n0 {}\n", objects.len() + 1));
        out.extend_from_slice(b"0000000000 65535 f \n");
        for offset in offsets {
            push_fmt(&mut out, format_args!("{offset:010} 00000 n \n"));
        }
        push_fmt(
            &mut out,
            format_args!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
                objects.len() + 1
            ),
        );
        out
    }
}

fn push_fmt(out: &mut Vec<u8>, args: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let _ = write!(out, "{args}");
}

fn encode_pdf_string(text: &str, out: &mut Vec<u8>) {
    for ch in text.chars() {
        let byte = unicode_to_winansi(ch);
        match byte {
            b'(' => out.extend_from_slice(b"\\("),
            b')' => out.extend_from_slice(b"\\)"),
            b'\\' => out.extend_from_slice(b"\\\\"),
            b => out.push(b),
        }
    }
}

fn unicode_to_winansi(ch: char) -> u8 {
    match ch {
        '\u{0020}'..='\u{007E}' | '\u{00A0}'..='\u{00FF}' => ch as u8,
        '\u{20AC}' => 0x80, // €
        '\u{2026}' => 0x85, // …
        '\u{2018}' => 0x91, // ‘
        '\u{2019}' => 0x92, // ’
        '\u{201C}' => 0x93, // “
        '\u{201D}' => 0x94, // ”
        '\u{2022}' => 0x95, // •
        '\u{2013}' => 0x96, // –
        '\u{2014}' => 0x97, // —
        '\u{2122}' => 0x99, // ™
        '\n' | '\r' | '\t' => b' ',
        _ => b'?',
    }
}
