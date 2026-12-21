use egui::*;
use palette::Srgb;

use super::{picker::ColorPicker, swatch::Swatch};
use crate::Theme;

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
        let open_id = self.picker.id.with("open");

        let theme = Theme::of(ui);
        let mut response = ui.add(
            Button::new(())
                .stroke(theme.stroke(theme.palette.control))
                .fill(if self.indeterminate {
                    Color32::from_white_alpha(0)
                } else {
                    Srgb::from(*self.picker.rgb).to_color32()
                })
                .min_size(Vec2::splat(Theme::of(ui).control_height)),
        );

        let mut open = ui.data(|data| data.get_temp(open_id)).unwrap_or(false);
        if response.clicked() {
            open = !open;
        }

        let child_open = Popup::is_any_open(ui.ctx());

        let popup = Popup::from_response(&response)
            .open_bool(&mut open)
            .close_behavior(PopupCloseBehavior::IgnoreClicks)
            .align(RectAlign::TOP)
            .show(|ui| ui.add(self.picker));

        if let Some(popup) = &popup {
            if popup.inner.changed() {
                response.mark_changed();
            }
            if popup.response.clicked_elsewhere() && !child_open && !response.clicked() {
                open = false;
            }
        }

        ui.data_mut(|data| data.insert_temp(open_id, open));
        response
    }
}
