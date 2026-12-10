//! Linear (1D) barcodes — DNS1D style API.

use std::io::Cursor;

use barcoders::sym::code128::Code128;
use barcoders::sym::code39::Code39;
use barcoders::sym::ean13::EAN13;
use barcoders::sym::ean8::EAN8;
use barcoders::sym::tf::TF;
use base64::Engine;
use image::{ImageBuffer, ImageFormat, Rgba};

use crate::escape::escape_markup;
use crate::error::{Error, Result};
use crate::Rgb;

/// Rendering options for 1D barcodes.
#[derive(Debug, Clone)]
pub struct Options1d {
    /// Single module / bar width in pixels (default 2).
    pub bar_width: u32,
    /// Barcode height in pixels (default 60).
    pub height: u32,
    /// Bar / label color (default black).
    pub color: Rgb,
    /// PNG background; `None` = transparent.
    pub background: Option<Rgb>,
    /// Draw human-readable value (SVG defaults this on via [`Dns1d::get_barcode_svg`]).
    pub show_code: bool,
    /// Omit XML declaration in SVG.
    pub inline: bool,
    /// Quiet-zone padding in pixels.
    pub padding: u32,
}

impl Default for Options1d {
    fn default() -> Self {
        Self {
            bar_width: 2,
            height: 60,
            color: Rgb::BLACK,
            background: None,
            show_code: false,
            inline: false,
            padding: 0,
        }
    }
}

/// Linear barcode generator (Code 128, Code 39, EAN, 2 of 5, …).
#[derive(Debug, Default, Clone)]
pub struct Dns1d {
    #[allow(dead_code)]
    store_path: Option<String>,
}

impl Dns1d {
    pub fn new() -> Self {
        Self::default()
    }

    /// Directory used by path helpers (reserved for PHP parity).
    pub fn set_stor_path(mut self, path: impl Into<String>) -> Self {
        self.store_path = Some(path.into());
        self
    }

    /// SVG markup. When options are otherwise default, `show_code` defaults to true (PHP parity).
    pub fn get_barcode_svg(&self, code: &str, typ: &str, opts: Options1d) -> Result<String> {
        let opts = normalize_1d(opts);
        let show = if !opts.show_code
            && !opts.inline
            && opts.padding == 0
            && opts.background.is_none()
            && opts.bar_width == 2
            && opts.height == 60
            && opts.color == Rgb::BLACK
        {
            true
        } else {
            opts.show_code
        };
        self.render_svg(code, typ, &opts, show)
    }

    /// HTML div markup for a 1D barcode.
    pub fn get_barcode_html(&self, code: &str, typ: &str, opts: Options1d) -> Result<String> {
        let opts = normalize_1d(opts);
        let bars = encode_1d(code, typ)?;
        let mut bar_h = opts.height;
        if opts.show_code && bar_h > 14 {
            bar_h -= 12;
        }
        let runs = bar_runs(&bars, opts.bar_width);
        let bars_w: u32 = runs.iter().map(|(w, _)| w).sum();
        let pad = opts.padding;
        let font_size = 12u32;
        let label_h = if opts.show_code { font_size + 8 } else { 0 };
        let w = bars_w + 2 * pad;
        let h = bar_h + 2 * pad + label_h;

        let mut out = String::new();
        out.push_str(&format!(
            "<div style=\"font-size:0;position:relative;width:{w}px;height:{h}px;\">\n"
        ));
        let mut x = 0u32;
        for (run_w, dark) in &runs {
            if *dark {
                out.push_str(&format!(
                    "<div style=\"background-color:{};width:{}px;height:{}px;position:absolute;left:{}px;top:{}px;\">&nbsp;</div>\n",
                    opts.color.css(),
                    run_w,
                    bar_h,
                    pad + x,
                    pad
                ));
            }
            x += run_w;
        }
        if opts.show_code {
            out.push_str(&format!(
                "<div style=\"position:absolute;bottom:{}px;left:{}px;text-align:center;color:{};width:{}px;font-size:{}px;\">{}</div>",
                pad,
                pad,
                opts.color.css(),
                bars_w,
                font_size,
                escape_markup(code)
            ));
        }
        out.push_str("\n</div>\n");
        Ok(out)
    }

    /// Raw PNG bytes for a 1D barcode.
    pub fn get_barcode_png(&self, code: &str, typ: &str, opts: Options1d) -> Result<Vec<u8>> {
        let opts = normalize_1d(opts);
        let bars = encode_1d(code, typ)?;
        let img = render_png_1d(&bars, &opts)?;
        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, ImageFormat::Png)
            .map_err(|e| Error::Image(e.to_string()))?;
        Ok(buf.into_inner())
    }

    /// Base64-encoded PNG (PHP helper parity).
    pub fn get_barcode_png_base64(&self, code: &str, typ: &str, opts: Options1d) -> Result<String> {
        let raw = self.get_barcode_png(code, typ, opts)?;
        Ok(base64::engine::general_purpose::STANDARD.encode(raw))
    }

    fn render_svg(&self, code: &str, typ: &str, opts: &Options1d, show: bool) -> Result<String> {
        let bars = encode_1d(code, typ)?;
        let mut bar_h = opts.height;
        if show && bar_h > 14 {
            bar_h -= 12;
        }
        let runs = bar_runs(&bars, opts.bar_width);
        let bars_w: u32 = runs.iter().map(|(w, _)| w).sum();
        let pad = opts.padding;
        let label_h = if show { 14u32 } else { 0 };
        let w = bars_w + 2 * pad;
        let h = bar_h + 2 * pad + label_h;

        let mut out = String::new();
        if !opts.inline {
            out.push_str("<?xml version=\"1.0\" standalone=\"no\"?>\n");
            out.push_str("<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd\">\n");
        }
        out.push_str(&format!(
            "<svg width=\"{w}\" height=\"{h}\" version=\"1.1\" xmlns=\"http://www.w3.org/2000/svg\" shape-rendering=\"crispEdges\">\n"
        ));
        out.push_str(&format!(
            "\t<g id=\"bars\" fill=\"{}\" stroke=\"none\">\n",
            opts.color.css()
        ));
        let mut x = 0u32;
        for (run_w, dark) in &runs {
            if *dark {
                out.push_str(&format!(
                    "\t\t<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" />\n",
                    pad + x,
                    pad,
                    run_w,
                    bar_h
                ));
            }
            x += run_w;
        }
        if show {
            out.push_str(&format!(
                "\t<text x=\"{}\" text-anchor=\"middle\" y=\"{}\" id=\"code\" fill=\"{}\" font-size=\"12px\">{}</text>\n",
                pad + bars_w / 2,
                pad + bar_h + 12,
                opts.color.css(),
                escape_markup(code)
            ));
        }
        out.push_str("\t</g>\n</svg>\n");
        Ok(out)
    }
}

fn normalize_1d(mut o: Options1d) -> Options1d {
    if o.bar_width == 0 {
        o.bar_width = 2;
    }
    if o.height == 0 {
        o.height = 60;
    }
    o
}

fn encode_1d(code: &str, typ: &str) -> Result<Vec<u8>> {
    let typ = typ.trim().to_ascii_uppercase();
    let encoded = match typ.as_str() {
        "C128" | "C128A" | "C128B" | "C128C" | "CODE128" => {
            let payload = ensure_code128_charset(code);
            Code128::new(&payload)
                .map_err(|e| Error::Encoding(e.to_string()))?
                .encode()
        }
        "C39" | "CODE39" => Code39::new(code)
            .map_err(|e| Error::Encoding(e.to_string()))?
            .encode(),
        "C39+" | "CODE39+" => Code39::with_checksum(code)
            .map_err(|e| Error::Encoding(e.to_string()))?
            .encode(),
        "EAN13" => EAN13::new(code)
            .map_err(|e| Error::Encoding(e.to_string()))?
            .encode(),
        "EAN8" => EAN8::new(code)
            .map_err(|e| Error::Encoding(e.to_string()))?
            .encode(),
        "I25" | "ITF" => TF::interleaved(code)
            .map_err(|e| Error::Encoding(e.to_string()))?
            .encode(),
        "S25" => TF::standard(code)
            .map_err(|e| Error::Encoding(e.to_string()))?
            .encode(),
        other => return Err(Error::UnsupportedSymbology(other.to_string())),
    };
    Ok(encoded)
}

/// barcoders Code128 requires an explicit character-set start; default to B.
fn ensure_code128_charset(code: &str) -> String {
    let mut chars = code.chars();
    match chars.next() {
        Some('À' | 'Ɓ' | 'Ć') => code.to_string(),
        _ => format!("Ɓ{code}"),
    }
}

/// Collapse binary modules into (width_px, is_dark) runs.
fn bar_runs(modules: &[u8], bar_width: u32) -> Vec<(u32, bool)> {
    let mut runs = Vec::new();
    if modules.is_empty() {
        return runs;
    }
    let mut current = modules[0] != 0;
    let mut count = 1u32;
    for &m in &modules[1..] {
        let dark = m != 0;
        if dark == current {
            count += 1;
        } else {
            runs.push((count * bar_width, current));
            current = dark;
            count = 1;
        }
    }
    runs.push((count * bar_width, current));
    runs
}

fn render_png_1d(modules: &[u8], opts: &Options1d) -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>> {
    let runs = bar_runs(modules, opts.bar_width);
    let bars_w: u32 = runs.iter().map(|(w, _)| w).sum();
    let pad = opts.padding;
    let w = bars_w + 2 * pad;
    let h = opts.height + 2 * pad;
    let bg = match opts.background {
        Some(c) => Rgba([c.r, c.g, c.b, 255]),
        None => Rgba([255, 255, 255, 0]),
    };
    let fg = Rgba([opts.color.r, opts.color.g, opts.color.b, 255]);
    let mut img = ImageBuffer::from_pixel(w, h, bg);
    let mut x = 0u32;
    for (run_w, dark) in runs {
        if dark {
            for dx in 0..run_w {
                for dy in 0..opts.height {
                    img.put_pixel(pad + x + dx, pad + dy, fg);
                }
            }
        }
        x += run_w;
    }
    Ok(img)
}
