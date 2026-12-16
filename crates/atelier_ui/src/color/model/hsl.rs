use egui::*;

use super::ColorModel;
use crate::color::channel::Channel;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Hsl {
    pub hue: f32,
    pub saturation: f32,
    pub lightness: f32,
}

impl ColorModel for Hsl {
    fn from_rgb([r, g, b]: [f32; 3]) -> Self {
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let lightness = (max + min) / 2.0;
        let spread = 1.0 - (2.0 * lightness - 1.0).abs();

        if delta == 0.0 || spread <= 0.0 {
            return Self {
                hue: 0.0,
                saturation: 0.0,
                lightness,
            };
        }

        let sixth = if max == r {
            ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };

        Self {
            hue: sixth * 60.0,
            saturation: delta / spread,
            lightness,
        }
    }

    fn to_rgb(self) -> [f32; 3] {
        let amount = self.saturation * self.lightness.min(1.0 - self.lightness);
        let channel = |n: f32| {
            let k = (n + self.hue / 30.0).rem_euclid(12.0);
            self.lightness - amount * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
        };
        [channel(0.0), channel(8.0), channel(4.0)]
    }

    fn show_channels(&mut self, ui: &mut Ui) -> Response {
        Channel::DEGREES.show(ui, &mut self.hue)
            | Channel::PERCENT.show(ui, &mut self.saturation)
            | Channel::PERCENT.show(ui, &mut self.lightness)
    }
}
