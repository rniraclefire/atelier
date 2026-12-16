mod hsl;
mod hsv;
mod oklab;

use egui::*;

pub(crate) use hsl::Hsl;
pub(crate) use hsv::Hsv;
pub(crate) use oklab::{Oklab, Oklch};

pub(crate) trait ColorModel: Sized {
    fn from_rgb(rgb: [f32; 3]) -> Self;
    fn to_rgb(self) -> [f32; 3];
    fn show_channels(&mut self, ui: &mut Ui) -> Response;
}
