use egui::*;

use super::ColorModel;
use crate::color::channel::Channel;

const GAMUT_SEARCH_STEPS: u32 = 20;
const GAMUT_TOLERANCE: f32 = 1e-4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Oklab {
    pub lightness: f32,
    pub a: f32,
    pub b: f32,
}

impl Oklab {
    fn decode(channel: f32) -> f32 {
        let magnitude = channel.abs();

        let linear = if magnitude <= 0.04045 {
            magnitude / 12.92
        } else {
            ((magnitude + 0.055) / 1.055).powf(2.4)
        };

        linear.copysign(channel)
    }

    fn encode(channel: f32) -> f32 {
        let magnitude = channel.abs();

        let gamma = if magnitude <= 0.003_130_8 {
            magnitude * 12.92
        } else {
            1.055 * magnitude.powf(1.0 / 2.4) - 0.055
        };

        gamma.copysign(channel)
    }

    fn to_linear(self) -> [f32; 3] {
        let l = (self.lightness + 0.396_337_78 * self.a + 0.215_803_76 * self.b).powi(3);
        let m = (self.lightness - 0.105_561_346 * self.a - 0.063_854_17 * self.b).powi(3);
        let s = (self.lightness - 0.089_484_18 * self.a - 1.291_485_5 * self.b).powi(3);
        [
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
            -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        ]
    }

    fn in_gamut(self) -> bool {
        self.to_linear()
            .iter()
            .all(|channel| (-GAMUT_TOLERANCE..=1.0 + GAMUT_TOLERANCE).contains(channel))
    }
}

impl ColorModel for Oklab {
    fn from_rgb(rgb: [f32; 3]) -> Self {
        let [r, g, b] = rgb.map(Self::decode);
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        Self {
            lightness: 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            a: 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            b: 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        }
    }

    fn to_rgb(self) -> [f32; 3] {
        self.to_linear().map(Self::encode)
    }

    fn show_channels(&mut self, ui: &mut Ui) -> Response {
        Channel::PERCENT.show(ui, &mut self.lightness)
            | Channel::AXIS.show(ui, &mut self.a)
            | Channel::AXIS.show(ui, &mut self.b)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Oklch {
    pub lightness: f32,
    pub chroma: f32,
    pub hue: f32,
}

impl Oklch {
    fn to_oklab(self) -> Oklab {
        let radians = self.hue.to_radians();
        Oklab {
            lightness: self.lightness,
            a: self.chroma * radians.cos(),
            b: self.chroma * radians.sin(),
        }
    }

    fn within_gamut(self) -> Self {
        if self.to_oklab().in_gamut() {
            return self;
        }

        let (mut inside, mut outside) = (0.0, self.chroma);

        for _ in 0..GAMUT_SEARCH_STEPS {
            let middle = (inside + outside) / 2.0;
            if (Self {
                chroma: middle,
                ..self
            })
            .to_oklab()
            .in_gamut()
            {
                inside = middle;
            } else {
                outside = middle;
            }
        }
        Self {
            chroma: inside,
            ..self
        }
    }
}

impl ColorModel for Oklch {
    fn from_rgb(rgb: [f32; 3]) -> Self {
        let lab = Oklab::from_rgb(rgb);
        Self {
            lightness: lab.lightness,
            chroma: lab.a.hypot(lab.b),
            hue: lab.b.atan2(lab.a).to_degrees().rem_euclid(360.0),
        }
    }

    fn to_rgb(self) -> [f32; 3] {
        self.within_gamut().to_oklab().to_rgb()
    }

    fn show_channels(&mut self, ui: &mut Ui) -> Response {
        Channel::PERCENT.show(ui, &mut self.lightness)
            | Channel::CHROMA.show(ui, &mut self.chroma)
            | Channel::DEGREES.show(ui, &mut self.hue)
    }
}
