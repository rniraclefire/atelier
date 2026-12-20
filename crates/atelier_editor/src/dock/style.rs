use atelier_ui::Theme;
use egui::{Color32, Context, CornerRadius, LayerId, Margin, Rect, Stroke};
use egui_dock::{Style, TabInteractionStyle};

use super::Layout;

pub struct TabButton {
    pub layer: LayerId,
    pub rect: Rect,
}

impl Layout {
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

    pub(super) fn paint_tab_dividers(ctx: &Context, theme: &Theme, tabs: &[TabButton]) {
        let c = &theme.palette;
        let px = ctx.pixels_per_point().recip() * theme.stroke_width;

        for button in tabs {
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
