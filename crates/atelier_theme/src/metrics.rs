use egui::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Metrics {
    pub gap: f32,
    pub padding: f32,
    pub control_padding: f32,
    pub indent: f32,

    pub control_height: f32,
    pub row_height: f32,
    pub icon_size: f32,
    pub icon_inner: f32,

    pub corner_radius: u8,
    pub stroke: f32,

    pub handle_size: f32,
    pub handle_stroke: f32,
    pub marker_size: f32,

    pub popup_width: f32,
    pub tooltip_width: f32,
    pub menu_rows: u8,
}

impl Metrics {
    pub const DEFAULT: Self = Self {
        gap: 6.0,
        padding: 6.0,
        control_padding: 6.0,
        indent: 18.0,

        control_height: 24.0,
        row_height: 28.0,
        icon_size: 20.0,
        icon_inner: 12.0,

        corner_radius: 4,
        stroke: 1.0,

        handle_size: 12.0,
        handle_stroke: 2.0,
        marker_size: 8.0,

        popup_width: 280.0,
        tooltip_width: 240.0,
        menu_rows: 20,
    };

    pub fn padding_margin(&self) -> Margin {
        Margin::same(Self::to_margin(self.padding))
    }

    pub fn control_margin(&self) -> Margin {
        Margin::symmetric(Self::to_margin(self.control_padding), 0)
    }

    pub fn corner_radius(&self) -> CornerRadius {
        CornerRadius::same(self.corner_radius)
    }

    pub fn control_size(&self) -> Vec2 {
        Vec2::splat(self.control_height)
    }

    pub fn apply(&self, spacing: &mut style::Spacing) {
        spacing.item_spacing = Vec2::splat(self.gap);
        spacing.icon_spacing = self.gap;
        spacing.menu_spacing = self.gap;
        spacing.indent = self.indent;

        spacing.button_padding = vec2(self.control_padding, 0.0);
        spacing.window_margin = self.padding_margin();
        spacing.menu_margin = self.padding_margin();

        spacing.interact_size.y = self.control_height;
        spacing.icon_width = self.icon_size;
        spacing.icon_width_inner = self.icon_inner;

        spacing.menu_width = self.popup_width;
        spacing.tooltip_width = self.tooltip_width;
        spacing.combo_height = self.row_height * f32::from(self.menu_rows);
    }

    fn to_margin(value: f32) -> i8 {
        value.round() as i8
    }
}
