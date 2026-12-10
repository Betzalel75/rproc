//! Colors reused by the Rust glue when it builds per-row / per-series data for
//! Slint. The full palette also lives in `ui/theme.slint` (the `Theme` global);
//! these mirror the handful the glue needs to set programmatically.

use std::sync::atomic::{AtomicBool, Ordering};

use slint::Color;

use crate::ThemeMode;

#[cfg(test)]
mod tests;

impl ThemeMode {
    pub fn from_stored(value: u8) -> Self {
        match value {
            n if n == Self::Light as u8 => Self::Light,
            n if n == Self::Dark as u8 => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn from_config(value: &str) -> Self {
        match value.trim() {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

static DARK: AtomicBool = AtomicBool::new(true);

pub fn set_dark(dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
}

fn pick(dark: u32, light: u32) -> Color {
    let rgb = if DARK.load(Ordering::Relaxed) {
        dark
    } else {
        light
    };
    Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

pub fn accent() -> Color {
    pick(0x60CDFF, 0x0067C0)
}
pub fn text() -> Color {
    pick(0xE6E6E6, 0x1A1A1A)
}
pub fn text_dim() -> Color {
    pick(0x9A9A9A, 0x5C5C5C)
}
pub fn ok() -> Color {
    pick(0x55D17C, 0x16723A)
}
pub fn warn() -> Color {
    pick(0xFFC44D, 0x805500)
}
pub fn err() -> Color {
    pick(0xFF6B6B, 0xB4232B)
}

pub fn graph_cpu() -> Color {
    pick(0x39A7FF, 0x0067B8)
}
pub fn graph_ram() -> Color {
    pick(0xB46AFF, 0x783BC4)
}
pub fn graph_disk() -> Color {
    pick(0x4EE0B3, 0x087858)
}
pub fn graph_net() -> Color {
    pick(0xFFB04E, 0x995000)
}
pub fn graph_gpu() -> Color {
    pick(0xFF5C8A, 0xB72256)
}
