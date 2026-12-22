use egui::*;

use crate::UiExt;

pub struct Toolbar;

impl Toolbar {
    pub fn separator(ui: &mut Ui) {
        ui.add(Separator::default().vertical().spacing(0.0));
    }

    pub fn show<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        ui.scope(|ui| {
            ui.use_compact_spacing();

            let inner = Frame::new()
                .inner_margin(ui.theme().metrics.padding_margin())
                .show(ui, |ui| ui.horizontal(add_contents).inner)
                .inner;

            ui.add(Separator::default().spacing(0.0));

            inner
        })
    }
}
