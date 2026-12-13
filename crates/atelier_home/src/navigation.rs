use atelier_ui::icons::{self, Icon};
use egui::*;
use egui_shadcn::{Theme, *};

#[derive(Debug, Clone, Copy)]
pub enum NavigationItem {
    Create,
    Open,
    ScanFolder,

    Link {
        icon: Icon,
        label: &'static str,
        url: &'static str,
    },
}

impl NavigationItem {
    pub const GROUPS: &[(&'static str, &[Self])] = &[
        ("Places", &[Self::Create, Self::Open, Self::ScanFolder]),
        (
            "Community",
            &[Self::Link {
                label: "GitHub",
                icon: icons::github,
                url: "https://github.com/teamfireworks/atelier",
            }],
        ),
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Create => "Create",
            Self::Open => "Open",
            Self::ScanFolder => "Scan Folder",
            Self::Link {
                label,
                icon: _,
                url: _,
            } => label,
        }
    }

    pub fn icon(&self) -> Icon {
        match self {
            Self::Create => icons::plus,
            Self::Open => icons::folder,
            Self::ScanFolder => icons::binoculars,
            Self::Link {
                label: _,
                icon,
                url: _,
            } => *icon,
        }
    }
}

pub struct Navigation;

impl Navigation {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        ctx: &mut SidebarContext,
        theme: &Theme,
    ) -> Option<NavigationItem> {
        let mut result: Option<NavigationItem> = None;

        sidebar(ui, theme, ctx, SidebarProps::new(), |ui, ctx| {
            ui.set_min_height(ui.available_height());

            sidebar_header(ui, ctx, |ui, _| {
                ui.label("Atelier");
            });

            sidebar_content(ui, ctx, |ui, ctx| {
                ui.spacing_mut().item_spacing.y = 12.0;

                for (label, items) in NavigationItem::GROUPS {
                    sidebar_group(ui, ctx, SidebarGroupProps::new(), |ui| {
                        sidebar_group_label(ui, theme, ctx, SidebarGroupLabelProps::new(*label));

                        for item in *items {
                            sidebar_menu_item(ui, |ui| {
                                if sidebar_menu_button(
                                    ui,
                                    theme,
                                    ctx,
                                    SidebarMenuButtonProps::new(item.label())
                                        .icon(item.icon())
                                        .show_label_when_collapsed(false),
                                )
                                .clicked()
                                {
                                    result = Some(*item);
                                };
                            });
                        }
                    });
                }
            });
        });

        result
    }
}
