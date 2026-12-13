mod content;
mod navigation;

use std::path::PathBuf;

use egui::*;
use egui_shadcn::*;
use rfd::FileDialog;

use crate::{
    content::Content,
    navigation::{Navigation, NavigationItem},
};

#[derive(Default)]
pub struct Home {
    navigation_open: bool,
}

impl Home {
    pub fn save_place() -> Option<PathBuf> {
        FileDialog::new()
            .add_filter("Roblox Place", &[".rbxl"])
            .save_file()
    }

    pub fn pick_place() -> Option<PathBuf> {
        FileDialog::new()
            .add_filter("Roblox Place", &[".rbxl"])
            .pick_file()
    }

    pub fn navigate(&mut self, ui: &mut Ui, item: NavigationItem) {
        match item {
            NavigationItem::Create if let Some(path) = Self::save_place() => {
                todo!()
            }

            NavigationItem::Open if let Some(path) = Self::pick_place() => {
                todo!()
            }

            NavigationItem::ScanFolder if let Some(path) = FileDialog::new().pick_file() => {
                todo!()
            }

            NavigationItem::Link {
                label: _,
                icon: _,
                url,
            } => ui.ctx().open_url(OpenUrl::new_tab(url)),

            _ => {}
        }
    }

    pub fn show(&mut self, ctx: &Context, theme: &egui_shadcn::Theme) {
        CentralPanel::default().show(ctx, |ui| {
            let navigation_open = &mut self.navigation_open.clone();

            sidebar_provider(
                ui,
                SidebarProviderProps::new(Id::new("home"), navigation_open),
                |ui, ctx| {
                    ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                        if let Some(item) = Navigation.show(ui, ctx, theme) {
                            self.navigate(ui, item);
                        }

                        Content.show(ui, ctx, theme);
                    })
                },
            );

            self.navigation_open = *navigation_open;
        });
    }
}
