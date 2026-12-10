# barcode-rs

Rust port of [milon/barcode](https://github.com/milon/barcode) — generate 1D and 2D
barcodes as **SVG**, **HTML**, and **PNG** with a DNS1D / DNS2D style API.

## Install

```toml
[dependencies]
barcode = { git = "https://github.com/milon/barcode-rs" }
```

## Quick start

```rust
use barcode::{Dns1d, Dns2d, Options1d, Options2d, Rgb};

fn main() -> barcode::Result<()> {
    let d1 = Dns1d::new();
    let svg = d1.get_barcode_svg(
        "CODE128DEMO",
        "C128",
        Options1d {
            show_code: true,
            inline: true,
            ..Default::default()
        },
    )?;
    println!("{svg}");

    let d2 = Dns2d::new();
    let png = d2.get_barcode_png(
        "https://milon.im",
        "QRCODE",
        Options2d {
            module: 6,
            background: Some(Rgb::WHITE),
            ..Default::default()
        },
    )?;
    std::fs::write("qr.png", png)?;
    Ok(())
}
```

## Symbologies

| API | Types |
|-----|--------|
| **DNS1D** | `C128`, `C39`, `C39+`, `EAN13`, `EAN8`, `I25`, `S25` |
| **DNS2D** | `QRCODE`, `DATAMATRIX` |

Type names match the PHP package where possible. Encoding uses
[barcoders](https://crates.io/crates/barcoders), [qrcode](https://crates.io/crates/qrcode),
and [datamatrix](https://crates.io/crates/datamatrix).

`PDF417` is reserved for parity with the PHP/Go ports but is not available on
stable Rust yet.

## Security

SVG/HTML human-readable labels escape `&`, `<`, and `>` (same class of fix as
milon/barcode v13.6.1) so attacker-controlled values are safe under unescaped
templates.

## License

MIT — © Nuruzzaman Milon
