use egui::Color32;

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,

    pub sunken: Color32,
    pub background: Color32,
    pub surface: Color32,
    pub control: Color32,
    pub divider: Color32,

    pub text: Color32,
    pub weak_text: Color32,

    pub accent: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

impl Palette {
    pub const DARK: Self = Self {
        dark: true,
        sunken: Color32::from_gray(28),
        background: Color32::from_gray(36),
        surface: Color32::from_gray(42),
        control: Color32::from_gray(56),
        divider: Color32::from_gray(12),
        text: Color32::from_gray(240),
        weak_text: Color32::from_gray(128),
        accent: Color32::from_rgb(0x02, 0xEE, 0x9F),
        warning: Color32::from_rgb(0xF2, 0xB5, 0x44),
        danger: Color32::from_rgb(0xF0, 0x5A, 0x5A),
    };

    pub const LIGHT: Self = Self {
        dark: false,
        sunken: Color32::from_gray(255),
        background: Color32::from_gray(245),
        surface: Color32::from_gray(237),
        control: Color32::from_gray(220),
        divider: Color32::from_gray(196),
        text: Color32::from_gray(30),
        weak_text: Color32::from_gray(127),
        accent: Color32::from_rgb(0x00, 0xA0, 0x70),
        warning: Color32::from_rgb(0xB8, 0x7A, 0x00),
        danger: Color32::from_rgb(0xD0, 0x3A, 0x3A),
    };

    pub fn hovered(&self, fill: Color32) -> Color32 {
        fill.lerp_to_gamma(self.text, 0.12)
    }

    pub fn active(&self, fill: Color32) -> Color32 {
        fill.lerp_to_gamma(self.text, 0.24)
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
        self.accent.lerp_to_gamma(self.background, 0.65)
    }

    pub fn on(&self, fill: Color32) -> Color32 {
        let luma = (0.299 * f32::from(fill.r())
            + 0.587 * f32::from(fill.g())
            + 0.114 * f32::from(fill.b()))
            / 255.0;
        if luma > 0.5 {
            fill.lerp_to_gamma(Color32::BLACK, 0.85)
        } else {
            Color32::WHITE
        }
    }
}
