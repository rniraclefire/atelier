use atelier_theme::Theme;
use egui::*;
use egui_dock::{Style, TabInteractionStyle};

use super::Layout;

pub struct TabButton {
    pub layer: LayerId,
    pub rect: Rect,
}

impl Layout {
    pub fn style(theme: &Theme, egui_style: &egui::Style) -> Style {
        let Theme { palette, metrics, .. } = &theme;
        let mut s = Style::from_egui(egui_style);

        s.dock_area_padding = None;
        s.main_surface_border_stroke = Stroke::NONE;
        s.main_surface_border_rounding = CornerRadius::ZERO;

        s.separator.width = metrics.stroke;
        s.separator.color_idle = palette.divider;
        s.separator.color_hovered = palette.accent();
        s.separator.color_dragged = palette.accent();

        s.tab_bar.bg_fill = palette.sunken;
        s.tab_bar.height = metrics.row_height;
        s.tab_bar.corner_radius = CornerRadius::ZERO;
        s.tab_bar.hline_color = palette.divider;

        s.tab.spacing = 0.0;
        s.tab.tab_body.stroke = Stroke::NONE;
        s.tab.tab_body.corner_radius = CornerRadius::ZERO;
        s.tab.tab_body.bg_fill = palette.background;
        s.tab.tab_body.inner_margin = Margin::ZERO;
        s.tab.hline_below_active_tab_name = false;

        s.buttons.close_tab_color = palette.midground;
        s.buttons.close_tab_active_color = palette.foreground;
        s.buttons.close_tab_bg_fill = palette.control;

        let tab = |bg_fill, text_color| TabInteractionStyle {
            outline_color: Color32::TRANSPARENT,
            corner_radius: CornerRadius::ZERO,
            bg_fill,
            text_color,
        };

        s.tab.active = tab(palette.background, palette.foreground);
        s.tab.focused = tab(palette.background, palette.foreground);
        s.tab.inactive = tab(palette.sunken, palette.midground);
        s.tab.hovered = tab(palette.hovered(palette.sunken), palette.foreground);
        s.tab.active_with_kb_focus = s.tab.active.clone();
        s.tab.focused_with_kb_focus = s.tab.focused.clone();
        s.tab.inactive_with_kb_focus = s.tab.hovered.clone();

        s
    }

    pub(super) fn paint_tab_dividers(ctx: &Context, theme: &Theme, tabs: &[TabButton]) {
        let c = &theme.palette;
        let px = ctx.pixels_per_point().recip() * theme.metrics.stroke;

        for button in tabs {
            let painter = ctx.layer_painter(button.layer);
            let r = button.rect;

            painter.vline(r.right() - px, r.top()..=r.bottom() - px, Stroke::new(px, c.divider));
        }
    }
}
