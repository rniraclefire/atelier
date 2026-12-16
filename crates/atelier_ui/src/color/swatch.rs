use egui::*;
use palette::{Srgb, convert::FromColorUnclamped};

pub trait Swatch {
    fn to_color32(self) -> Color32;
}

impl<C> Swatch for C
where
    Srgb: FromColorUnclamped<C>,
{
    fn to_color32(self) -> Color32 {
        let srgb: Srgb<u8> = Srgb::from_color_unclamped(self).into_format();
        Color32::from_rgb(srgb.red, srgb.green, srgb.blue)
    }
}
