use egui::*;

use crate::Theme;

use super::{
    channel::Channel,
    model::{ColorModel, Hsl, Hsv, Oklab, Oklch},
};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Notation {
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
            Self::Hex => "Hex",
            Self::Rgb => "RGB",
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
        ComboBox::from_id_salt(id)
            .selected_text(self.label())
            .show_ui(ui, |ui| {
                for notation in Self::ALL {
                    ui.selectable_value(self, notation, notation.label());
                }
            })
            .response
    }

    pub fn show_editor(self, ui: &mut Ui, id: Id, rgb: &mut [f32; 3]) -> Response {
        match self {
            Self::Rgb => {
                let [r, g, b] = rgb;
                Channel::BYTE.show(ui, r) | Channel::BYTE.show(ui, g) | Channel::BYTE.show(ui, b)
            }
            Self::Hex => Self::show_hex(ui, id.with("hex"), rgb),
            Self::Hsl => Self::show_model::<Hsl>(ui, rgb),
            Self::Hsv => Self::show_model::<Hsv>(ui, rgb),
            Self::Oklch => Self::show_model::<Oklch>(ui, rgb),
            Self::Oklab => Self::show_model::<Oklab>(ui, rgb),
        }
    }

    fn show_model<M: ColorModel>(ui: &mut Ui, rgb: &mut [f32; 3]) -> Response {
        let mut model = M::from_rgb(*rgb);
        let response = model.show_channels(ui);
        if response.changed() {
            *rgb = model.to_rgb();
        }
        response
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
        let response = ui.add(
            TextEdit::singleline(&mut text)
                .margin(theme.interact_margin())
                .min_size(vec2(0.0, theme.control_height))
                .vertical_align(Align::Center)
                .id(id),
        );

        if response.changed()
            && let Some(parsed) = Self::parse_hex(&text)
        {
            *rgb = parsed;
        }

        if response.has_focus() {
            ui.data_mut(|data| data.insert_temp(id, text));
        } else {
            ui.data_mut(|data| data.remove::<String>(id));
        }

        response
    }

    fn format_hex(rgb: [f32; 3]) -> String {
        let color = Hsv::from_rgb(rgb).to_color32();
        format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b())
    }

    fn parse_hex(text: &str) -> Option<[f32; 3]> {
        let digits = text.trim().trim_start_matches('#');
        if !digits.chars().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        let full: String = match digits.len() {
            3 => digits.chars().flat_map(|digit| [digit, digit]).collect(),
            6 => digits.to_owned(),
            _ => return None,
        };
        let value = u32::from_str_radix(&full, 16).ok()?;
        Some([16, 8, 0].map(|shift| ((value >> shift) & 0xFF) as f32 / 255.0))
    }
}
