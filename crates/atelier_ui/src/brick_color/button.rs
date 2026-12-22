use egui::*;
use rbx_dom_weak::types::BrickColor;

use super::picker::BrickColorPicker;
use crate::{AnchoredPopup, UiExt};

pub struct BrickColorButton<'a> {
    id: Id,
    value: &'a mut BrickColor,
    indeterminate: bool,
}

impl<'a> BrickColorButton<'a> {
    const MIXED: &'static str = "—";

    pub fn new(id: Id, value: &'a mut BrickColor) -> Self {
        Self { id, value, indeterminate: false }
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }
}

impl Widget for BrickColorButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.theme();
        let rgb = self.value.to_color3uint8();
        let (fill, name) = if self.indeterminate {
            (Color32::TRANSPARENT, Self::MIXED.to_owned())
        } else {
            (Color32::from_rgb(rgb.r, rgb.g, rgb.b), self.value.to_string())
        };

        let mut response = ui.add(
            Button::new(())
                .stroke(theme.stroke(theme.palette.control))
                .fill(fill)
                .min_size(Vec2::splat(theme.metrics.control_height)),
        );
        ui.label(name);

        let id = self.id;
        let value = self.value;
        let changed = AnchoredPopup::new(id)
            .show(&response, |ui| ui.add(BrickColorPicker::new(id, value)).changed())
            .is_some_and(|popup| popup.inner);

        if changed {
            response.mark_changed();
        }

        response
    }
}
