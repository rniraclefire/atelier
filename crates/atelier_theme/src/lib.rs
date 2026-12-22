mod metrics;
mod palette;
mod swatch;
mod typography;

use egui::*;
use serde::{Deserialize, Serialize};

pub use crate::{
    metrics::Metrics,
    palette::{Palette, Scheme},
    swatch::{Swatch, Swatches},
    typography::{Face, Typography},
};

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Theme {
    pub palette: Palette,
    pub metrics: Metrics,
    pub typography: Typography,
}

impl Default for Theme {
    fn default() -> Self {
        Self { palette: Palette::DARK, metrics: Metrics::DEFAULT, typography: Typography::DEFAULT }
    }
}

impl Theme {
    pub fn of(ui: &Ui) -> Self {
        Self::of_ctx(ui.ctx())
    }

    pub fn of_ctx(ctx: &Context) -> Self {
        ctx.data(|data| data.get_temp(Self::id())).unwrap_or_default()
    }

    pub fn install(&self, ctx: &Context) {
        ctx.all_styles_mut(|style| self.apply(style));
        ctx.data_mut(|data| data.insert_temp(Self::id(), *self));
    }

    pub fn stroke(&self, color: Color32) -> Stroke {
        Stroke::new(self.metrics.stroke, color)
    }

    pub fn divider_stroke(&self) -> Stroke {
        self.stroke(self.palette.divider)
    }

    pub fn frame(&self) -> Frame {
        Frame::new().fill(self.palette.background).inner_margin(self.metrics.padding_margin())
    }

    pub fn window_frame(&self) -> Frame {
        self.frame()
            .fill(self.palette.surface)
            .stroke(self.divider_stroke())
            .corner_radius(self.metrics.corner_radius())
    }

    fn id() -> Id {
        Id::new("atelier_theme")
    }

    fn apply(&self, style: &mut Style) {
        style.interaction.selectable_labels = false;

        self.metrics.apply(&mut style.spacing);
        self.typography.apply(&mut style.text_styles);

        style.visuals = if self.palette.dark { Visuals::dark() } else { Visuals::light() };
        self.apply_visuals(&mut style.visuals);
    }

    fn apply_visuals(&self, visuals: &mut Visuals) {
        let palette = &self.palette;

        visuals.panel_fill = palette.background;
        visuals.window_fill = palette.surface;
        visuals.faint_bg_color = palette.surface;
        visuals.extreme_bg_color = palette.sunken;
        visuals.text_edit_bg_color = Some(palette.sunken);

        visuals.window_corner_radius = self.metrics.corner_radius();
        visuals.menu_corner_radius = self.metrics.corner_radius();
        visuals.window_stroke = self.divider_stroke();
        visuals.window_shadow = Shadow::NONE;
        visuals.popup_shadow = Shadow::NONE;

        visuals.weak_text_color = Some(palette.midground);
        visuals.hyperlink_color = palette.accent();
        visuals.warn_fg_color = palette.warning();
        visuals.error_fg_color = palette.danger();

        visuals.selection.bg_fill = palette.selection();
        visuals.selection.stroke = self.stroke(palette.on(palette.selection()));

        visuals.button_frame = true;
        self.apply_widgets(&mut visuals.widgets);
    }

    fn apply_widgets(&self, widgets: &mut style::Widgets) {
        let palette = &self.palette;

        widgets.noninteractive.bg_stroke = self.divider_stroke();
        widgets.noninteractive.fg_stroke.color = palette.foreground;

        for (widget, fill) in [
            (&mut widgets.inactive, palette.control),
            (&mut widgets.hovered, palette.hovered(palette.control)),
            (&mut widgets.active, palette.active(palette.control)),
            (&mut widgets.open, palette.active(palette.control)),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = Stroke::NONE;
            widget.fg_stroke = self.stroke(palette.midground);
            widget.corner_radius = self.metrics.corner_radius();
            widget.expansion = 0.0;
        }
    }
}
