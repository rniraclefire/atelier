use egui::*;
use palette::{Hsl, Hsv, Oklab, OklabHue, Oklch, RgbHue, Srgb, convert::FromColorUnclamped};

use super::channel::Channel;
use crate::Theme;

const GAMUT_SEARCH_STEPS: u32 = 20;
const GAMUT_TOLERANCE: f32 = 1e-4;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Notation {
    #[default]
    Rgb,
    Hex,
    Hsl,
    Hsv,
    Oklch,
    Oklab,
}

impl Notation {
    pub const ALL: [Self; 6] = [
        Self::Rgb,
        Self::Hex,
        Self::Hsl,
        Self::Hsv,
        Self::Oklch,
        Self::Oklab,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Rgb => "RGB",
            Self::Hex => "Hex",
            Self::Hsl => "HSL",
            Self::Hsv => "HSV",
            Self::Oklch => "OKLCH",
            Self::Oklab => "OKLab",
        }
    }

    pub fn load(ui: &Ui, id: Id) -> Self {
        ui.data(|data| data.get_temp(id)).unwrap_or_default()
    }

    pub fn store(self, ui: &Ui, id: Id) {
        ui.data_mut(|data| data.insert_temp(id, self));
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

    pub fn show_editor(self, ui: &mut Ui, id: Id, rgb: &mut [f32; 3]) -> Response {
        match self {
            Self::Rgb => {
                let [r, g, b] = rgb;
                Channel::BYTE.show(ui, r) | Channel::BYTE.show(ui, g) | Channel::BYTE.show(ui, b)
            }

            Self::Hex => Self::show_hex(ui, id.with("hex"), rgb),

            Self::Hsl => Self::show_space(ui, rgb, |ui, hsl: &mut Hsl| {
                let mut hue = hsl.hue.into_positive_degrees();
                let response = Channel::DEGREES.show(ui, &mut hue)
                    | Channel::PERCENT.show(ui, &mut hsl.saturation)
                    | Channel::PERCENT.show(ui, &mut hsl.lightness);
                hsl.hue = RgbHue::from_degrees(hue);
                response
            }),

            Self::Hsv => Self::show_space(ui, rgb, |ui, hsv: &mut Hsv| {
                let mut hue = hsv.hue.into_positive_degrees();
                let response = Channel::DEGREES.show(ui, &mut hue)
                    | Channel::PERCENT.show(ui, &mut hsv.saturation)
                    | Channel::PERCENT.show(ui, &mut hsv.value);
                hsv.hue = RgbHue::from_degrees(hue);
                response
            }),

            Self::Oklch => Self::show_space(ui, rgb, |ui, oklch: &mut Oklch| {
                let mut hue = oklch.hue.into_positive_degrees();
                let response = Channel::PERCENT.show(ui, &mut oklch.l)
                    | Channel::CHROMA.show(ui, &mut oklch.chroma)
                    | Channel::DEGREES.show(ui, &mut hue);
                oklch.hue = OklabHue::from_degrees(hue);
                if response.changed() {
                    *oklch = Self::hold_in_srgb(*oklch);
                }
                response
            }),

            Self::Oklab => Self::show_space(ui, rgb, |ui, oklab: &mut Oklab| {
                Channel::PERCENT.show(ui, &mut oklab.l)
                    | Channel::AXIS.show(ui, &mut oklab.a)
                    | Channel::AXIS.show(ui, &mut oklab.b)
            }),
        }
    }

    fn show_space<C>(
        ui: &mut Ui,
        rgb: &mut [f32; 3],
        channels: impl FnOnce(&mut Ui, &mut C) -> Response,
    ) -> Response
    where
        C: FromColorUnclamped<Srgb>,
        Srgb: FromColorUnclamped<C>,
    {
        let mut color = C::from_color_unclamped(Srgb::from(*rgb));
        let response = channels(ui, &mut color);
        if response.changed() {
            *rgb = Srgb::from_color_unclamped(color).into();
        }
        response
    }

    fn hold_in_srgb(oklch: Oklch) -> Oklch {
        let fits = |chroma: f32| {
            let srgb = Srgb::from_color_unclamped(Oklch { chroma, ..oklch });
            [srgb.red, srgb.green, srgb.blue]
                .iter()
                .all(|channel| (-GAMUT_TOLERANCE..=1.0 + GAMUT_TOLERANCE).contains(channel))
        };
        if fits(oklch.chroma) {
            return oklch;
        }

        let (mut inside, mut outside) = (0.0, oklch.chroma);
        for _ in 0..GAMUT_SEARCH_STEPS {
            let middle = f32::midpoint(inside, outside);
            if fits(middle) {
                inside = middle;
            } else {
                outside = middle;
            }
        }

        Oklch {
            chroma: inside,
            ..oklch
        }
    }

    fn show_hex(ui: &mut Ui, id: Id, rgb: &mut [f32; 3]) -> Response {
        let focused = ui.memory(|memory| memory.has_focus(id));
        let mut text = if focused {
            ui.data(|data| data.get_temp::<String>(id))
                .unwrap_or_else(|| Self::format_hex(*rgb))
        } else {
            Self::format_hex(*rgb)
        };

        let theme = Theme::of(ui);
        let mut output = TextEdit::singleline(&mut text)
            .margin(theme.interact_margin())
            .min_size(vec2(0.0, theme.control_height))
            .vertical_align(Align::Center)
            .id(id)
            .show(ui);

        if output.response.gained_focus() {
            let all = text::CCursorRange::two(
                text::CCursor::new(0),
                text::CCursor::new(text.chars().count()),
            );
            output.state.cursor.set_char_range(Some(all));
            output.state.store(ui.ctx(), id);
        }

        let response = output.response;

        if response.changed()
            && let Some(parsed) = Self::parse_hex(&text)
        {
            *rgb = parsed.into_format::<f32>().into();
        }

        if response.has_focus() {
            ui.data_mut(|data| data.insert_temp(id, text));
        } else {
            ui.data_mut(|data| data.remove::<String>(id));
        }

        response
    }

    fn parse_hex(text: &str) -> Option<Srgb<u8>> {
        let text = text.trim();
        let digits = text.trim_start_matches('#');
        if !digits.chars().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        text.parse().ok()
    }

    fn format_hex(rgb: [f32; 3]) -> String {
        let srgb: Srgb<u8> = Srgb::from(rgb).into_format();
        format!("#{srgb:X}")
    }
}
