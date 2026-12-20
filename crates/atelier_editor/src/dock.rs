mod style;

use atelier_explorer::Explorer;
use atelier_properties::Properties;
use atelier_session::Session;
use atelier_ui::Theme;
use atelier_viewport::Viewport;
use egui::{Ui, WidgetText};
use egui_dock::{DockArea, DockState, NodeIndex, TabViewer};
use style::TabButton;

pub enum Panel {
    Explorer,
    Properties,
    Viewport,
    Output,
    Assets,
    Animation,
    Plugin { id: Box<str>, title: Box<str> },
    Script,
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
            Self::Script => "",
        }
    }
}

#[derive(Default)]
pub struct Panels {
    explorer: Explorer,
    properties: Properties,
    viewport: Viewport,
}

struct PanelViewer<'a> {
    session: &'a mut Session,
    panels: &'a mut Panels,
    tabs: Vec<TabButton>,
}

impl TabViewer for PanelViewer<'_> {
    type Tab = Panel;

    fn title(&mut self, panel: &mut Self::Tab) -> WidgetText {
        panel.title().into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut Self::Tab) {
        match *tab {
            Panel::Explorer => self.panels.explorer.show(ui, self.session),
            Panel::Properties => self.panels.properties.show(ui, self.session),
            Panel::Viewport => self.panels.viewport.show(ui, self.session),
            _ => {
                ui.label("WIP");
            }
        }
    }

    fn on_tab_button(&mut self, _tab: &mut Self::Tab, response: &egui::Response) {
        self.tabs.push(TabButton {
            layer: response.layer_id,
            rect: response.rect,
        });
    }
}

pub struct Layout {
    dock: DockState<Panel>,
}

impl Layout {
    const SIDEBAR_SHARE: f32 = 0.25;
    const PROPERTIES_SHARE: f32 = 0.5;
    const OUTPUT_SHARE: f32 = 0.25;

    pub fn show(&mut self, ui: &mut Ui, session: &mut Session, panels: &mut Panels) {
        let theme = Theme::of(ui);
        let style = Self::style(&theme, ui.style());

        let mut viewer = PanelViewer {
            session,
            panels,
            tabs: Vec::new(),
        };

        DockArea::new(&mut self.dock)
            .style(style)
            .show_leaf_collapse_buttons(false)
            .show_leaf_close_all_buttons(false)
            .show_add_buttons(false)
            .show_inside(ui, &mut viewer);

        Self::paint_tab_dividers(ui.ctx(), &theme, &viewer.tabs);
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
