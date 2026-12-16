use egui::*;
use palette::Hsv;

use crate::{Theme, color::swatch::Swatch};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Harmony {
    #[default]
    Monochromatic,
    Complementary,
    SplitComplementary,
    Analogous,
    Triadic,
    Tetradic,
    Square,
}

impl Harmony {
    pub const ALL: [Self; 7] = [
        Self::Monochromatic,
        Self::Complementary,
        Self::SplitComplementary,
        Self::Analogous,
        Self::Triadic,
        Self::Tetradic,
        Self::Square,
    ];

    pub fn load(ui: &Ui, id: Id) -> Self {
        ui.data(|data| data.get_temp(id)).unwrap_or_default()
    }

    pub fn store(self, ui: &Ui, id: Id) {
        ui.data_mut(|data| data.insert_temp(id, self));
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Monochromatic => "Monochromatic",
            Self::Complementary => "Complementary",
            Self::SplitComplementary => "Split Complementary",
            Self::Analogous => "Analogous",
            Self::Triadic => "Triadic",
            Self::Tetradic => "Tetradic",
            Self::Square => "Square",
        }
    }

    pub fn hue_offsets(self) -> &'static [f32] {
        match self {
            Self::Monochromatic => &[],
            Self::Complementary => &[0.0, 180.0],
            Self::SplitComplementary => &[0.0, 150.0, 210.0],
            Self::Analogous => &[0.0, -30.0, 30.0],
            Self::Triadic => &[0.0, 120.0, 240.0],
            Self::Tetradic => &[0.0, 60.0, 180.0, 240.0],
            Self::Square => &[0.0, 90.0, 180.0, 270.0],
        }
    }

    pub fn colors(self, base: Hsv) -> Vec<Hsv> {
        if matches!(self, Self::Monochromatic) {
            const STEPS: [f32; 11] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0];
            let mut colors = Vec::with_capacity(STEPS.len());
            for lightness in STEPS {
                colors.push(Hsv::new(base.hue, base.saturation, lightness));
            }
            colors
        } else {
            let hue_offsets = self.hue_offsets();
            let mut colors = Vec::with_capacity(hue_offsets.len());
            for offset in hue_offsets {
                colors.push(Hsv::new(base.hue + *offset, base.saturation, base.value));
            }
            colors
        }
    }

    pub fn show_combo(&mut self, ui: &mut Ui, id: Id) -> Response {
        let before = *self;
        let mut response = ComboBox::from_id_salt(id)
            .selected_text(self.label())
            .show_ui(ui, |ui| {
                Theme::style_menu(ui);
                for harmony in Self::ALL {
                    ui.selectable_value(self, harmony, harmony.label());
                }
            })
            .response;

        if *self != before {
            response.mark_changed();
            ui.ctx().request_repaint();
        }

        response
    }

    pub fn show_swatches(self, ui: &mut Ui, base: Hsv) -> Option<Hsv> {
        let theme = Theme::of(ui);
        let colors = self.colors(base);
        let last = colors.len() - 1;
        let mut picked = None;

        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let width = ui.available_width() / colors.len() as f32;

            for (index, color) in colors.iter().enumerate() {
                let button = Button::new("")
                    .fill(color.to_color32())
                    .corner_radius(Self::corners(index, last, theme.radius))
                    .min_size(vec2(width, theme.control_height));

                if ui.add(button).clicked() {
                    picked = Some(*color);
                }
            }
        });

        picked
    }

    fn corners(index: usize, last: usize, radius: u8) -> CornerRadius {
        let left = if index == 0 { radius } else { 0 };
        let right = if index == last { radius } else { 0 };
        CornerRadius {
            nw: left,
            sw: left,
            ne: right,
            se: right,
        }
    }
}
