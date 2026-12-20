use atelier_document::Document;
use atelier_explorer::Explorer;
use atelier_graphics::Graphics;
use atelier_host::{Host, Session};
use atelier_properties::Properties;
use atelier_ui::Theme;
use atelier_viewport::Viewport;
use egui::{Color32, CornerRadius, LayerId, Margin, Rect, Stroke, Ui, WidgetText};
use egui_dock::{DockArea, DockState, NodeIndex, Style, TabInteractionStyle, TabViewer};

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

struct TabButton {
    layer: LayerId,
    rect: Rect,
}

struct PanelViewer<'p, 'h> {
    panels: &'p mut Panels,
    host: &'p mut Host<'h>,
    tabs: Vec<TabButton>,
}

impl TabViewer for PanelViewer<'_, '_> {
    type Tab = Panel;

    fn title(&mut self, panel: &mut Self::Tab) -> WidgetText {
        panel.title().into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut Self::Tab) {
        match *tab {
            Panel::Explorer => self.panels.explorer.show(ui, self.host),
            Panel::Properties => self.panels.properties.show(ui, self.host),
            Panel::Viewport => self.panels.viewport.show(ui, self.host),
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

    pub fn style(theme: &Theme, egui_style: &egui::Style) -> Style {
        let c = &theme.palette;
        let mut s = Style::from_egui(egui_style);

        s.dock_area_padding = None;
        s.main_surface_border_stroke = Stroke::NONE;
        s.main_surface_border_rounding = CornerRadius::ZERO;

        s.separator.width = theme.stroke_width;
        s.separator.color_idle = c.divider;
        s.separator.color_hovered = c.accent;
        s.separator.color_dragged = c.accent;

        s.tab_bar.bg_fill = c.sunken;
        s.tab_bar.height = theme.row_height;
        s.tab_bar.corner_radius = CornerRadius::ZERO;
        s.tab_bar.hline_color = c.divider;

        s.tab.spacing = 0.0;
        s.tab.tab_body.stroke = Stroke::NONE;
        s.tab.tab_body.corner_radius = CornerRadius::ZERO;
        s.tab.tab_body.bg_fill = c.background;
        s.tab.tab_body.inner_margin = Margin::ZERO;
        s.tab.hline_below_active_tab_name = false;

        s.buttons.close_tab_color = c.weak_text;
        s.buttons.close_tab_active_color = c.text;
        s.buttons.close_tab_bg_fill = c.control;

        let tab = |bg_fill, text_color| TabInteractionStyle {
            outline_color: Color32::TRANSPARENT,
            corner_radius: CornerRadius::ZERO,
            bg_fill,
            text_color,
        };

        s.tab.active = tab(c.background, c.text);
        s.tab.focused = tab(c.background, c.text);
        s.tab.inactive = tab(c.sunken, c.weak_text);
        s.tab.hovered = tab(c.hovered(c.sunken), c.text);
        s.tab.active_with_kb_focus = s.tab.active.clone();
        s.tab.focused_with_kb_focus = s.tab.focused.clone();
        s.tab.inactive_with_kb_focus = s.tab.hovered.clone();

        s
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        document: &mut Document,
        graphics: &Graphics,
        session: &mut Session,
        panels: &mut Panels,
    ) {
        let theme = Theme::of(ui);
        let style = Self::style(&theme, ui.style());

        let host = &mut Host {
            document,
            graphics,
            session,
        };

        let mut viewer = PanelViewer {
            host,
            panels,
            tabs: Vec::new(),
        };

        DockArea::new(&mut self.dock)
            .style(style)
            .show_leaf_collapse_buttons(false)
            .show_leaf_close_all_buttons(false)
            .show_add_buttons(false)
            .show_inside(ui, &mut viewer);

        let ctx = ui.ctx();
        let c = &theme.palette;
        let px = ctx.pixels_per_point().recip() * theme.stroke_width;

        for button in &viewer.tabs {
            let painter = ctx.layer_painter(button.layer);
            let r = button.rect;

            painter.vline(
                r.right() - px,
                r.top()..=r.bottom() - px,
                Stroke::new(px, c.divider),
            );
        }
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
