use std::sync::Arc;

use egui::*;

use crate::Palette;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub palette: Palette,

    pub spacing: f32,
    pub indent: f32,
    pub label_fraction: f32,

    pub control_height: f32,
    pub row_height: f32,
    pub icon_size: f32,
    pub icon_inner_size: f32,

    pub popup_width: f32,
    pub tooltip_width: f32,
    pub combo_rows: u8,

    pub radius: u8,
    pub stroke_width: f32,

    pub handle_size: f32,
    pub handle_stroke_width: f32,
    pub marker_size: f32,
    pub marker_opacity: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            palette: Palette::DARK,

            spacing: 6.0,
            indent: 18.0,
            label_fraction: 0.5,

            control_height: 24.0,
            row_height: 28.0,
            icon_size: 20.0,
            icon_inner_size: 12.0,

            popup_width: 280.0,
            tooltip_width: 240.0,
            combo_rows: 20,

            radius: 4,
            stroke_width: 1.0,

            handle_size: 12.0,
            handle_stroke_width: 2.0,
            marker_size: 8.0,
            marker_opacity: 0.5,
        }
    }
}

impl Theme {
    pub fn of(ui: &Ui) -> Self {
        Self::of_ctx(ui.ctx())
    }

    pub fn of_ctx(ctx: &Context) -> Self {
        ctx.data(|data| data.get_temp::<Self>(Id::NULL)).unwrap_or_default()
    }

    pub fn install(&self, ctx: &Context) {
        ctx.all_styles_mut(|style| self.apply(style));
        ctx.data_mut(|data| data.insert_temp(Id::NULL, *self));
    }

    pub fn style_menu(ui: &mut Ui) {
        let spacing = Self::of(ui).spacing;
        ui.spacing_mut().button_padding = vec2(spacing, 0.0);
        ui.spacing_mut().item_spacing.y = 0.0;
    }

    pub fn corner_radius(&self) -> CornerRadius {
        CornerRadius::same(self.radius)
    }

    pub fn stroke(&self, color: Color32) -> Stroke {
        Stroke::new(self.stroke_width, color)
    }

    pub fn divider_stroke(&self) -> Stroke {
        self.stroke(self.palette.divider)
    }

    pub fn marker_stroke(&self) -> Stroke {
        self.stroke(self.palette.text.gamma_multiply(self.marker_opacity))
    }

    pub fn margin(&self) -> Margin {
        Margin::same(Self::to_margin(self.spacing))
    }

    pub fn interact_margin(&self) -> Margin {
        Margin::symmetric(Self::to_margin(self.spacing), 0)
    }

    pub fn frame(&self) -> Frame {
        Frame::new().fill(self.palette.background).inner_margin(self.spacing)
    }

    pub fn window_frame(&self) -> Frame {
        self.frame().stroke(self.divider_stroke()).corner_radius(self.radius)
    }

    fn apply(&self, style: &mut Style) {
        style.interaction.selectable_labels = false;
        self.apply_spacing(&mut style.spacing);

        style.visuals = if self.palette.dark { Visuals::dark() } else { Visuals::light() };
        self.apply_visuals(&mut style.visuals);
    }

    fn apply_spacing(&self, spacing: &mut style::Spacing) {
        let gap = self.spacing;

        spacing.interact_size.y = self.control_height;
        spacing.button_padding = vec2(gap, 0.0);
        spacing.item_spacing = Vec2::splat(gap);
        spacing.icon_spacing = gap;
        spacing.menu_spacing = gap;
        spacing.indent = self.indent;

        spacing.menu_margin = self.margin();
        spacing.window_margin = self.margin();

        spacing.icon_width = self.icon_size;
        spacing.icon_width_inner = self.icon_inner_size;
        spacing.combo_height = self.row_height * f32::from(self.combo_rows);
        spacing.tooltip_width = self.tooltip_width;
    }

    fn apply_visuals(&self, visuals: &mut Visuals) {
        let palette = &self.palette;

        visuals.panel_fill = palette.background;
        visuals.window_fill = palette.surface;
        visuals.faint_bg_color = palette.surface;
        visuals.extreme_bg_color = palette.sunken;
        visuals.text_edit_bg_color = Some(palette.sunken);

        visuals.window_corner_radius = self.corner_radius();
        visuals.menu_corner_radius = self.corner_radius();
        visuals.window_stroke = self.divider_stroke();
        visuals.window_shadow = Shadow::NONE;
        visuals.popup_shadow = Shadow::NONE;

        visuals.weak_text_color = Some(palette.weak_text);
        visuals.hyperlink_color = palette.accent;
        visuals.warn_fg_color = palette.warning;
        visuals.error_fg_color = palette.danger;

        visuals.selection.bg_fill = palette.selection();
        visuals.selection.stroke = self.stroke(palette.on(palette.selection()));

        visuals.button_frame = true;
        self.apply_widgets(&mut visuals.widgets);
    }

    fn apply_widgets(&self, widgets: &mut style::Widgets) {
        let palette = &self.palette;

        widgets.noninteractive.bg_stroke = self.divider_stroke();
        widgets.noninteractive.fg_stroke.color = palette.text;

        for (widget, fill) in [
            (&mut widgets.inactive, palette.control),
            (&mut widgets.hovered, palette.hovered(palette.control)),
            (&mut widgets.active, palette.active(palette.control)),
            (&mut widgets.open, palette.active(palette.control)),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = Stroke::NONE;
            widget.fg_stroke = self.stroke(palette.text);
            widget.corner_radius = self.corner_radius();
            widget.expansion = 0.0;
        }
    }

    fn to_margin(value: f32) -> i8 {
        value.round() as i8
    }

    pub fn install_fonts(ctx: &Context) {
        let mut fonts = FontDefinitions::default();

        for (name, bytes, family) in [
            (
                "Katagami Sans",
                &include_bytes!("../assets/fonts/KatagamiSans[wght].ttf")[..],
                FontFamily::Proportional,
            ),
            (
                "Katagami Mono",
                &include_bytes!("../assets/fonts/KatagamiMono[wght].ttf")[..],
                FontFamily::Monospace,
            ),
        ] {
            fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
            fonts.families.entry(family).or_default().insert(0, name.to_owned());
        }

        ctx.set_fonts(fonts);
    }
}
