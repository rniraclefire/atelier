use egui::*;
use palette::Srgb;

use super::{picker::ColorPicker, swatch::Swatch};
use crate::{AnchoredPopup, Theme};

pub struct ColorButton<'a> {
    picker: ColorPicker<'a>,
    indeterminate: bool,
}

impl<'a> ColorButton<'a> {
    pub fn new(id: Id, rgb: &'a mut [f32; 3]) -> Self {
        Self { picker: ColorPicker::new(id, rgb), indeterminate: false }
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }
}

impl Widget for ColorButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let id = self.picker.id;
        let fill = if self.indeterminate {
            Color32::TRANSPARENT
        } else {
            Srgb::from(*self.picker.rgb).to_color32()
        };

        let mut response = ui.add(
            Button::new(())
                .stroke(theme.stroke(theme.palette.control))
                .fill(fill)
                .min_size(Vec2::splat(theme.control_height)),
        );

        let changed = AnchoredPopup::new(id)
            .align(RectAlign::TOP)
            .show(&response, |ui| ui.add(self.picker).changed())
            .is_some_and(|popup| popup.inner);

        if changed {
            response.mark_changed();
        }

        response
    }
}
