use egui::*;

use super::ColorModel;
use crate::color::channel::Channel;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Hsv {
    pub hue: f32,
    pub saturation: f32,
    pub value: f32,
}

impl Hsv {
    pub fn pure(hue: f32) -> Self {
        Self {
            hue,
            saturation: 1.0,
            value: 1.0,
        }
    }

    pub fn to_color32(self) -> Color32 {
        let [r, g, b] = self.to_rgb();
        Color32::from_rgb(Self::to_u8(r), Self::to_u8(g), Self::to_u8(b))
    }

    fn to_u8(channel: f32) -> u8 {
        (channel.clamp(0.0, 1.0) * 255.0).round() as u8
    }
}

impl ColorModel for Hsv {
    fn from_rgb([r, g, b]: [f32; 3]) -> Self {
        let value = r.max(g).max(b);
        let delta = value - r.min(g).min(b);

        if delta == 0.0 || value <= 0.0 {
            return Self {
                hue: 0.0,
                saturation: 0.0,
                value,
            };
        }

        let sixth = if value == r {
            ((g - b) / delta).rem_euclid(6.0)
        } else if value == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };

        Self {
            hue: sixth * 60.0,
            saturation: delta / value,
            value,
        }
    }

    fn to_rgb(self) -> [f32; 3] {
        let channel = |n: f32| {
            let k = (n + self.hue / 60.0).rem_euclid(6.0);
            self.value - self.value * self.saturation * k.min(4.0 - k).clamp(0.0, 1.0)
        };
        [channel(5.0), channel(3.0), channel(1.0)]
    }

    fn show_channels(&mut self, ui: &mut Ui) -> Response {
        Channel::DEGREES.show(ui, &mut self.hue)
            | Channel::PERCENT.show(ui, &mut self.saturation)
            | Channel::PERCENT.show(ui, &mut self.value)
    }
}
