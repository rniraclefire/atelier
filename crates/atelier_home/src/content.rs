use gpui_kit::{
    base::{h_flex, v_flex},
    component::{
        IconName, Sizable,
        button::{Button, ButtonVariants},
        input::Input,
        separator::Separator,
        toolbar::Toolbar,
    },
    *,
};

use crate::Home;

pub fn content(home: &Home, cx: &mut Context<Home>) -> impl IntoElement {
    v_flex()
        .flex_1()
        .h_full()
        .p(rems(0.25))
        .child(
            Toolbar::new("content_toolbar")
                .large()
                .content(
                    Button::new("toggle_sidebar")
                        .icon(if home.sidebar_collapsed {
                            IconName::PanelLeftOpen
                        } else {
                            IconName::PanelLeftClose
                        })
                        .on_click(cx.listener(|home, _, _, cx| {
                            home.sidebar_collapsed = !home.sidebar_collapsed;
                            cx.notify();
                        })),
                )
                .content(Input::new(&home.search).flex_1()),
        )
        .child(div().flex_1())
}
