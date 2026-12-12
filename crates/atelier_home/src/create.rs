use gpui_kit::{Render, div};

#[derive(Default)]
pub struct Create {}

impl Render for Create {
    fn render(
        &mut self,
        window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        div()
    }
}
