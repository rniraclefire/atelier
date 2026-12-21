use egui::*;

use crate::Theme;

pub struct Toolbar;

impl Toolbar {
    pub fn separator(ui: &mut Ui) {
        ui.add(Separator::default().vertical().spacing(0.0));
    }

    pub fn show<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let theme = Theme::of(ui);

        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;

            let inner = Frame::new()
                .inner_margin(theme.margin())
                .show(ui, |ui| ui.horizontal(add_contents).inner)
                .inner;

            ui.add(Separator::default().spacing(0.0));

            inner
        })
    }
}
