use crate::Color;
use crate::primitives::{LIGHT_TEXT, WHITE};

pub fn rounded(px: f32, radius_scale: f32) -> f32 {
    px * radius_scale
}

pub const fn with_alpha(color: Color, alpha: u8) -> Color {
    color.with_alpha(alpha)
}

pub fn on_color(background: Color) -> Color {
    if WHITE.contrast(background) >= LIGHT_TEXT.contrast(background) {
        WHITE
    } else {
        LIGHT_TEXT
    }
}
