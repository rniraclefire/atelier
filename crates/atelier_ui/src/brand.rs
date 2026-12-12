use gpui_kit::*;

pub const LOGOMARK: &[u8] = include_bytes!("../assets/logomark.svg");
pub const WORDMARK: &[u8] = include_bytes!("../assets/wordmark.svg");

pub fn logomark() -> Svg {
    svg().data(LOGOMARK).aspect_square()
}

pub fn wordmark() -> Svg {
    svg().data(WORDMARK).aspect_ratio(82.0 / 27.0)
}
