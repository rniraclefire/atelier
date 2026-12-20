use std::hash::Hash;

use egui::*;

use crate::Theme;

#[derive(Clone, Copy, Debug)]
pub struct SplitRow {
    id: Id,
    split: f32,
}

impl SplitRow {
    pub fn new(id_salt: impl Hash) -> Self {
        Self {
            id: Id::new(id_salt),
            split: 0.4,
        }
    }

    pub fn split(mut self, split: f32) -> Self {
        self.split = split.clamp(0.0, 1.0);
        self
    }

    fn height_id(&self) -> Id {
        self.id.with("height")
    }

    pub fn cached_height(&self, ctx: &Context) -> Option<f32> {
        ctx.data(|d| d.get_temp(self.height_id()))
    }

    pub fn show<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui, &mut Ui) -> R,
    ) -> InnerResponse<R> {
        let Theme { spacing, .. } = Theme::of(ui);
        let height = self
            .cached_height(ui.ctx())
            .unwrap_or(ui.spacing().interact_size.y);
        let available = ui.available_rect_before_wrap();
        let content_rect = Rect::from_min_size(
            available.left_top(),
            vec2(available.width() - spacing, height),
        );

        let split = content_rect.left() + content_rect.width() * self.split - spacing;

        let mut name_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    content_rect.min,
                    pos2(split, content_rect.bottom()),
                ))
                .layout(Layout::left_to_right(Align::Center)),
        );

        let mut value_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    pos2(split + spacing, content_rect.top()),
                    content_rect.right_bottom(),
                ))
                .layout(Layout::left_to_right(Align::Center)),
        );

        let inner = add_contents(&mut name_ui, &mut value_ui);

        let measured = name_ui
            .min_rect()
            .height()
            .max(value_ui.min_rect().height())
            .max(ui.spacing().interact_size.y);

        if self.cached_height(ui.ctx()) != Some(measured) {
            ui.data_mut(|d| d.insert_temp(self.height_id(), measured));
            ui.ctx().request_discard("SplitRow height changed");
        }

        let rect = Rect::from_min_size(content_rect.min, vec2(content_rect.width(), measured));
        ui.advance_cursor_after_rect(rect);

        let response = ui.interact(rect, self.id, Sense::hover());
        InnerResponse::new(inner, response)
    }
}
