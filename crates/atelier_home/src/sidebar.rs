use atelier_ui::{logomark, wordmark};
use gpui_kit::{
    component::{IconName, label::Label, sidebar::*, *},
    prelude::*,
    *,
};

use crate::{Home, create::Create};

pub fn sidebar(home: &Home, cx: &mut Context<Home>) -> impl IntoElement {
    Sidebar::new("home")
        .collapsed(home.sidebar_collapsed)
        .header(
            SidebarHeader::new().child(h_flex().gap_2().child(if home.sidebar_collapsed {
                logomark()
                    .size_4()
                    .text_color(cx.theme().foreground)
                    .into_any_element()
            } else {
                div()
                    .child(wordmark().h_8().text_color(cx.theme().foreground))
                    .py_neg_1()
                    .into_any_element()
            })),
        )
        .child(
            SidebarGroup::new("Places").child(
                SidebarMenu::new()
                    .child(
                        SidebarMenuItem::new("Create")
                            .icon(IconName::Plus)
                            .on_click(cx.listener(|_, _, _, cx| {
                                open_window(WindowOptions::default(), cx, |_, cx| {
                                    cx.new(|_| Create::default())
                                })
                                .detach_and_log_err(cx);
                            })),
                    )
                    .child(SidebarMenuItem::new("Open").icon(IconName::Folder))
                    .child(SidebarMenuItem::new("Scan Folder").icon(IconName::Search)),
            ),
        )
}
