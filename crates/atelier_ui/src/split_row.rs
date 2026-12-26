use std::hash::Hash;

use egui::*;

use crate::UiExt;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Measured {
    width: f32,
    height: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SplitRow {
    id: Id,
    split: f32,
}

impl SplitRow {
    pub fn new(id_salt: impl Hash) -> Self {
        Self { id: Id::new(id_salt), split: 0.5 }
    }

    pub fn split(mut self, split: f32) -> Self {
        self.split = split.clamp(0.0, 1.0);
        self
    }

    fn measured_id(&self) -> Id {
        self.id.with("measured")
    }

    fn measured(&self, ctx: &Context) -> Option<Measured> {
        ctx.data(|d| d.get_temp(self.measured_id()))
    }

    pub fn cached_height(&self, ctx: &Context) -> Option<f32> {
        self.measured(ctx).map(|measured| measured.height)
    }

    pub fn show<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui, &mut Ui) -> R,
    ) -> InnerResponse<R> {
        let theme = ui.theme();
        let min_height = ui.spacing().interact_size.y;

        let available = ui.available_rect_before_wrap();
        let width = available.width() - theme.metrics.gap;

        let cached = self.measured(ui.ctx());
        let height = cached
            .filter(|measured| measured.width == width)
            .map_or(min_height, |measured| measured.height);

        let content_rect = Rect::from_min_size(available.left_top(), vec2(width, height));
        let split = content_rect.left() + content_rect.width() * self.split - theme.metrics.gap;

        let mut name_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_min_max(content_rect.min, pos2(split, content_rect.bottom())))
                .layout(Layout::left_to_right(Align::Center)),
        );

        let mut value_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    pos2(split + theme.metrics.gap, content_rect.top()),
                    content_rect.right_bottom(),
                ))
                .layout(Layout::left_to_right(Align::Center)),
        );

        let inner = add_contents(&mut name_ui, &mut value_ui);

        let measured = Measured {
            width,
            height: name_ui.min_rect().height().max(value_ui.min_rect().height()).max(min_height),
        };

        if cached != Some(measured) {
            ui.data_mut(|d| d.insert_temp(self.measured_id(), measured));
            ui.ctx().request_discard("SplitRow height changed");
        }

        let rect = Rect::from_min_size(content_rect.min, vec2(width, measured.height));
        ui.advance_cursor_after_rect(rect);

        let response = ui.interact(rect, self.id, Sense::hover());
        InnerResponse::new(inner, response)
    }
}
