use atelier_core::Document;
use atelier_explorer::Explorer;
use egui::{Ui, WidgetText};
use egui_dock::{DockArea, DockState, NodeIndex, Style};

pub enum Panel {
    Explorer,
    Properties,
    Viewport,
    Output,
    Assets,
    Animation,
    Plugin { id: Box<str>, title: Box<str> },
}

impl Panel {
    pub fn title(&self) -> &str {
        match self {
            Self::Explorer => "Explorer",
            Self::Properties => "Properties",
            Self::Viewport => "Viewport",
            Self::Output => "Output",
            Self::Assets => "Assets",
            Self::Animation => "Animation",
            Self::Plugin { title, .. } => title,
        }
    }
}

#[derive(Default)]
pub struct Panels {
    explorer: Explorer,
}

struct PanelViewer<'a> {
    document: &'a mut Document,
    panels: &'a mut Panels,
}

impl egui_dock::TabViewer for PanelViewer<'_> {
    type Tab = Panel;

    fn title(&mut self, panel: &mut Self::Tab) -> WidgetText {
        panel.title().into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut Self::Tab) {
        match *tab {
            Panel::Explorer => self.panels.explorer.show(ui, self.document),

            _ => {
                ui.label("WIP");
            }
        };
    }
}

pub struct Layout {
    dock: DockState<Panel>,
}

impl Layout {
    const SIDEBAR_SHARE: f32 = 0.25;
    const PROPERTIES_SHARE: f32 = 0.5;
    const OUTPUT_SHARE: f32 = 0.25;

    pub fn show<'a>(
        &mut self,
        ui: &mut egui::Ui,
        document: &'a mut Document,
        panels: &'a mut Panels,
    ) {
        DockArea::new(&mut self.dock)
            .style(Style::from_egui(ui.style()))
            .show_inside(ui, &mut PanelViewer { document, panels });
    }
}

impl Default for Layout {
    fn default() -> Self {
        let mut dock = DockState::new(vec![Panel::Viewport, Panel::Assets]);
        let surface = dock.main_surface_mut();

        let [viewport, sidebar] = surface.split_left(
            NodeIndex::root(),
            Self::SIDEBAR_SHARE,
            vec![Panel::Explorer],
        );

        surface.split_below(
            sidebar,
            1.0 - Self::PROPERTIES_SHARE,
            vec![Panel::Properties],
        );

        surface.split_below(
            viewport,
            1.0 - Self::OUTPUT_SHARE,
            vec![Panel::Output, Panel::Animation],
        );

        Self { dock }
    }
}
