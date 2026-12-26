use egui::*;

use crate::UiExt;

pub enum ToolbarAlign {
    Top,
    Bottom,
}

pub struct Toolbar {
    align: ToolbarAlign,
}

impl Toolbar {
    pub fn top() -> Self {
        Self { align: ToolbarAlign::Top }
    }

    pub fn bottom() -> Self {
        Self { align: ToolbarAlign::Bottom }
    }

    pub fn divider(ui: &mut Ui) {
        ui.add(Separator::default().horizontal().spacing(0.0));
    }

    pub fn separator(ui: &mut Ui) {
        ui.add(Separator::default().vertical().spacing(0.0));
    }

    pub fn show<R>(
        &self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        ui.scope(|ui| {
            ui.use_compact_spacing();

            let bottom_up = ui.layout().main_dir() == Direction::BottomUp;
            let divider_first = matches!(self.align, ToolbarAlign::Bottom) != bottom_up;

            if divider_first {
                Self::divider(ui);
            }

            let inner = Frame::new()
                .inner_margin(ui.theme().metrics.padding_margin())
                .show(ui, |ui| ui.horizontal(add_contents).inner)
                .inner;

            if !divider_first {
                Self::divider(ui);
            }

            inner
        })
    }
}
