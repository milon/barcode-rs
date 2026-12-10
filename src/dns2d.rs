//! 2D barcodes — DNS2D style API (QR, Data Matrix; PDF417 reserved).

use std::io::Cursor;

use base64::Engine;
use datamatrix::{DataMatrix, SymbolList};
use image::{ImageBuffer, ImageFormat, Rgba};
use qrcode::QrCode;

use crate::error::{Error, Result};
use crate::Rgb;

/// Rendering options for 2D barcodes.
#[derive(Debug, Clone)]
pub struct Options2d {
    /// Module size in pixels (default 6).
    pub module: u32,
    /// Dark module color (default black).
    pub color: Rgb,
    /// PNG background; `None` = transparent.
    pub background: Option<Rgb>,
    /// Quiet-zone padding in pixels.
    pub padding: u32,
}

impl Default for Options2d {
    fn default() -> Self {
        Self {
            module: 6,
            color: Rgb::BLACK,
            background: None,
            padding: 0,
        }
    }
}

/// 2D barcode generator (QR, Data Matrix).
#[derive(Debug, Default, Clone)]
pub struct Dns2d {
    #[allow(dead_code)]
    store_path: Option<String>,
}

impl Dns2d {
    pub fn new() -> Self {
        Self::default()
    }

    /// Directory used by path helpers (reserved for PHP parity).
    pub fn set_stor_path(mut self, path: impl Into<String>) -> Self {
        self.store_path = Some(path.into());
        self
    }

    /// SVG markup for a 2D barcode.
    pub fn get_barcode_svg(&self, code: &str, typ: &str, opts: Options2d) -> Result<String> {
        let opts = normalize_2d(opts);
        let grid = encode_2d(code, typ)?;
        let module = opts.module;
        let pad = opts.padding;
        let w = grid.width * module + 2 * pad;
        let h = grid.height * module + 2 * pad;

        let mut out = String::new();
        out.push_str("<?xml version=\"1.0\" standalone=\"no\"?>\n");
        out.push_str(&format!(
            "<svg width=\"{w}\" height=\"{h}\" version=\"1.1\" xmlns=\"http://www.w3.org/2000/svg\" shape-rendering=\"crispEdges\">\n"
        ));
        out.push_str(&format!(
            "\t<g id=\"modules\" fill=\"{}\" stroke=\"none\">\n",
            opts.color.css()
        ));
        for y in 0..grid.height {
            let mut x = 0u32;
            while x < grid.width {
                if !grid.is_dark(x, y) {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < grid.width && grid.is_dark(x, y) {
                    x += 1;
                }
                out.push_str(&format!(
                    "\t\t<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" />\n",
                    pad + start * module,
                    pad + y * module,
                    (x - start) * module,
                    module
                ));
            }
        }
        out.push_str("\t</g>\n</svg>\n");
        Ok(out)
    }

    /// HTML div markup for a 2D barcode.
    pub fn get_barcode_html(&self, code: &str, typ: &str, opts: Options2d) -> Result<String> {
        let opts = normalize_2d(opts);
        let grid = encode_2d(code, typ)?;
        let module = opts.module;
        let pad = opts.padding;
        let w = grid.width * module + 2 * pad;
        let h = grid.height * module + 2 * pad;

        let mut out = String::new();
        out.push_str(&format!(
            "<div style=\"font-size:0;position:relative;width:{w}px;height:{h}px;\">\n"
        ));
        for y in 0..grid.height {
            let mut x = 0u32;
            while x < grid.width {
                if !grid.is_dark(x, y) {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < grid.width && grid.is_dark(x, y) {
                    x += 1;
                }
                out.push_str(&format!(
                    "<div style=\"background-color:{};width:{}px;height:{}px;position:absolute;left:{}px;top:{}px;\">&nbsp;</div>\n",
                    opts.color.css(),
                    (x - start) * module,
                    module,
                    pad + start * module,
                    pad + y * module
                ));
            }
        }
        out.push_str("</div>\n");
        Ok(out)
    }

    /// Raw PNG bytes for a 2D barcode.
    pub fn get_barcode_png(&self, code: &str, typ: &str, opts: Options2d) -> Result<Vec<u8>> {
        let opts = normalize_2d(opts);
        let grid = encode_2d(code, typ)?;
        let img = render_png_2d(&grid, &opts);
        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, ImageFormat::Png)
            .map_err(|e| Error::Image(e.to_string()))?;
        Ok(buf.into_inner())
    }

    /// Base64-encoded PNG.
    pub fn get_barcode_png_base64(&self, code: &str, typ: &str, opts: Options2d) -> Result<String> {
        let raw = self.get_barcode_png(code, typ, opts)?;
        Ok(base64::engine::general_purpose::STANDARD.encode(raw))
    }
}

fn normalize_2d(mut o: Options2d) -> Options2d {
    if o.module == 0 {
        o.module = 6;
    }
    o
}

struct Grid {
    width: u32,
    height: u32,
    /// Row-major; true = dark.
    cells: Vec<bool>,
}

impl Grid {
    fn is_dark(&self, x: u32, y: u32) -> bool {
        self.cells[(y * self.width + x) as usize]
    }
}

fn encode_2d(code: &str, typ: &str) -> Result<Grid> {
    let typ_upper = typ.trim().to_ascii_uppercase();
    if typ_upper == "QRCODE" || typ_upper == "QR" || typ_upper.starts_with("QRCODE,") {
        let qr = QrCode::new(code.as_bytes()).map_err(|e| Error::Encoding(e.to_string()))?;
        let width = qr.width() as u32;
        let cells: Vec<bool> = qr
            .to_colors()
            .into_iter()
            .map(|c| c == qrcode::Color::Dark)
            .collect();
        return Ok(Grid {
            width,
            height: width,
            cells,
        });
    }
    if typ_upper == "DATAMATRIX" {
        let dm = DataMatrix::encode_str(code, SymbolList::default())
            .map_err(|e| Error::Encoding(format!("{e:?}")))?;
        let bitmap = dm.bitmap();
        let width = bitmap.width() as u32;
        let height = bitmap.height() as u32;
        let mut cells = vec![false; (width * height) as usize];
        for (x, y) in bitmap.pixels() {
            cells[y * width as usize + x] = true;
        }
        return Ok(Grid {
            width,
            height,
            cells,
        });
    }
    if typ_upper == "PDF417" {
        return Err(Error::UnsupportedSymbology(
            "PDF417 (not yet available on stable Rust; use QRCODE or DATAMATRIX)".into(),
        ));
    }
    Err(Error::UnsupportedSymbology(format!(
        "{typ} (QRCODE, DATAMATRIX)"
    )))
}

fn render_png_2d(grid: &Grid, opts: &Options2d) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let module = opts.module;
    let pad = opts.padding;
    let w = grid.width * module + 2 * pad;
    let h = grid.height * module + 2 * pad;
    let bg = match opts.background {
        Some(c) => Rgba([c.r, c.g, c.b, 255]),
        None => Rgba([255, 255, 255, 0]),
    };
    let fg = Rgba([opts.color.r, opts.color.g, opts.color.b, 255]);
    let mut img = ImageBuffer::from_pixel(w, h, bg);
    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.is_dark(x, y) {
                for dy in 0..module {
                    for dx in 0..module {
                        img.put_pixel(pad + x * module + dx, pad + y * module + dy, fg);
                    }
                }
            }
        }
    }
    img
}
