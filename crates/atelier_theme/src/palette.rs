use egui::Color32;
use serde::{Deserialize, Serialize};

use crate::{Swatch, Swatches};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Scheme {
    Mono,
    Accent(Swatch),
    Multicolor { accent: Swatch, danger: Swatch, warning: Swatch },
}

impl Scheme {
    pub const DEFAULT: Self =
        Self::Multicolor { accent: Swatch::Teal, danger: Swatch::Red, warning: Swatch::Yellow };
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Palette {
    pub dark: bool,

    pub swatches: Swatches,
    pub scheme: Scheme,

    pub sunken: Color32,
    pub background: Color32,
    pub foreground: Color32,
    pub midground: Color32,
    pub surface: Color32,
    pub control: Color32,
    pub divider: Color32,
}

impl Palette {
    pub const DARK: Self = Self {
        dark: true,

        swatches: Swatches::DARK,
        scheme: Scheme::DEFAULT,

        sunken: Color32::from_gray(28),
        background: Color32::from_gray(36),
        foreground: Color32::from_gray(240),
        midground: Color32::from_gray(128),
        surface: Color32::from_gray(42),
        control: Color32::from_gray(56),
        divider: Color32::from_gray(12),
    };

    pub const LIGHT: Self = Self {
        dark: false,

        swatches: Swatches::LIGHT,
        scheme: Scheme::DEFAULT,

        sunken: Color32::from_gray(255),
        background: Color32::from_gray(245),
        foreground: Color32::from_gray(30),
        midground: Color32::from_gray(127),
        surface: Color32::from_gray(237),
        control: Color32::from_gray(220),
        divider: Color32::from_gray(196),
    };

    const DIM: f32 = 0.5;

    pub fn dimmed(&self, color: Color32) -> Color32 {
        color.gamma_multiply(Self::DIM)
    }

    pub fn swatch(&self, swatch: Swatch) -> Color32 {
        match self.scheme {
            Scheme::Mono => self.foreground,
            _ => self.swatches.get(swatch),
        }
    }

    pub fn accent(&self) -> Color32 {
        match self.scheme {
            Scheme::Mono => self.foreground,
            Scheme::Accent(accent) | Scheme::Multicolor { accent, .. } => self.swatches.get(accent),
        }
    }

    pub fn danger(&self) -> Color32 {
        match self.scheme {
            Scheme::Mono => self.foreground,
            Scheme::Accent(danger) | Scheme::Multicolor { danger, .. } => self.swatches.get(danger),
        }
    }

    pub fn warning(&self) -> Color32 {
        match self.scheme {
            Scheme::Mono => self.foreground,
            Scheme::Accent(warning) | Scheme::Multicolor { warning, .. } => {
                self.swatches.get(warning)
            }
        }
    }

    pub fn hovered(&self, base: Color32) -> Color32 {
        base.lerp_to_gamma(self.foreground, 0.12)
    }

    pub fn active(&self, base: Color32) -> Color32 {
        base.lerp_to_gamma(self.foreground, 0.24)
    }

    pub fn fill(&self, base: Color32, response: &egui::Response) -> Color32 {
        if response.is_pointer_button_down_on() || response.has_focus() {
            self.active(base)
        } else if response.hovered() {
            self.hovered(base)
        } else {
            base
        }
    }

    pub fn selection(&self) -> Color32 {
        self.accent().lerp_to_gamma(self.background, 0.65)
    }

    pub fn on(&self, fill: Color32) -> Color32 {
        let luma = (0.299 * f32::from(fill.r())
            + 0.587 * f32::from(fill.g())
            + 0.114 * f32::from(fill.b()))
            / 255.0;
        if luma > 0.5 { fill.lerp_to_gamma(Color32::BLACK, 0.85) } else { Color32::WHITE }
    }
}
