use egui::*;
use egui_shadcn::{Theme, *};

pub struct Content;

impl Content {
    pub fn show(&self, ui: &mut Ui, ctx: &mut SidebarContext, theme: &Theme) {
        ui.horizontal(|ui| {
            sidebar_trigger(ui, theme, ctx, "???");

            Input::new(ui.make_persistent_id("home_recents_search"))
                .placeholder("Search recents")
                .show(ui, theme, &mut String::new());
        });
    }
}
