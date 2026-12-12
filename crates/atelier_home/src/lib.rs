mod content;
mod create;
mod sidebar;

use gpui_kit::{
    base::{h_flex, input::InputState},
    *,
};

use crate::{content::content, sidebar::sidebar};

pub struct Home {
    sidebar_collapsed: bool,
    search: Entity<InputState>,
}

impl Home {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            sidebar_collapsed: false,
            search: cx.new(|cx| InputState::new(window, cx).placeholder("Search recents")),
        }
    }
}

impl Render for Home {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .size_full()
            .child(sidebar(self, cx))
            .child(content(self, cx))
    }
}
