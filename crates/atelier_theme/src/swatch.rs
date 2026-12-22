use egui::Color32;
use serde::{Deserialize, Serialize};
use strum::{EnumIter, IntoStaticStr};

#[derive(Clone, Copy, Debug, IntoStaticStr, EnumIter, Serialize, Deserialize)]
pub enum Swatch {
    Red,
    Orange,
    Yellow,
    Green,
    Teal,
    Blue,
    Violet,
    Pink,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Swatches {
    red: Color32,
    orange: Color32,
    yellow: Color32,
    green: Color32,
    teal: Color32,
    blue: Color32,
    violet: Color32,
    pink: Color32,
}

impl Swatches {
    pub const DARK: Self = Self {
        red: Color32::from_rgb(0xF0, 0x5A, 0x5A),
        orange: Color32::from_rgb(0xFC, 0x92, 0x52),
        yellow: Color32::from_rgb(0xF2, 0xB5, 0x44),
        green: Color32::from_rgb(0x86, 0xC6, 0x60),
        teal: Color32::from_rgb(0x02, 0xEE, 0x9F),
        blue: Color32::from_rgb(0x6E, 0xB6, 0xFF),
        violet: Color32::from_rgb(0xB8, 0x9E, 0xFF),
        pink: Color32::from_rgb(0xF7, 0x86, 0xBE),
    };

    pub const LIGHT: Self = Self {
        red: Color32::from_rgb(0xD0, 0x3A, 0x3A),
        orange: Color32::from_rgb(0xC4, 0x60, 0x16),
        yellow: Color32::from_rgb(0xB8, 0x7A, 0x00),
        green: Color32::from_rgb(0x56, 0x93, 0x2B),
        teal: Color32::from_rgb(0x00, 0xA0, 0x70),
        blue: Color32::from_rgb(0x27, 0x84, 0xD5),
        violet: Color32::from_rgb(0x88, 0x6A, 0xCF),
        pink: Color32::from_rgb(0xC0, 0x55, 0x8D),
    };

    pub fn get(&self, swatch: Swatch) -> Color32 {
        match swatch {
            Swatch::Red => self.red,
            Swatch::Orange => self.orange,
            Swatch::Yellow => self.yellow,
            Swatch::Green => self.green,
            Swatch::Teal => self.teal,
            Swatch::Blue => self.blue,
            Swatch::Violet => self.violet,
            Swatch::Pink => self.pink,
        }
    }
}
