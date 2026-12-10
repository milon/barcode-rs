//! Rust port of [milon/barcode](https://github.com/milon/barcode).
//!
//! Generate 1D and 2D barcodes as SVG, HTML, and PNG with a DNS1D / DNS2D style API.

mod dns1d;
mod dns2d;
mod escape;
mod error;

pub use dns1d::{Dns1d, Options1d};
pub use dns2d::{Dns2d, Options2d};
pub use error::{Error, Result};

/// RGB color (0–255).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    pub const WHITE: Self = Self {
        r: 255,
        g: 255,
        b: 255,
    };

    pub fn css(self) -> String {
        format!("rgb({},{},{})", self.r, self.g, self.b)
    }
}

impl Default for Rgb {
    fn default() -> Self {
        Self::BLACK
    }
}
