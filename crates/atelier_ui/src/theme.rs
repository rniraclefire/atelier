use egui::*;

use crate::Palette;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub palette: Palette,

    pub control_height: f32,
    pub row_height: f32,
    pub spacing: f32,
    pub label_fraction: f32,
    pub tooltip_width: f32,

    pub divider_width: f32,
    pub radius: u8,

    pub popup_width: f32,
    pub handle_size: f32,
    pub handle_stroke_width: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            palette: Palette::DARK,
            control_height: 24.0,
            row_height: 28.0,
            spacing: 6.0,
            label_fraction: 0.5,
            tooltip_width: 240.0,
            divider_width: 1.0,
            radius: 4,
            popup_width: 280.0,
            handle_size: 12.0,
            handle_stroke_width: 2.0,
        }
    }
}

impl Theme {
    pub fn of_ctx(ctx: &Context) -> Self {
        ctx.data(|data| data.get_temp::<Self>(Id::NULL))
            .unwrap_or_default()
    }

    pub fn of(ui: &Ui) -> Self {
        Self::of_ctx(ui.ctx())
    }

    pub fn install(&self, ctx: &Context) {
        ctx.all_styles_mut(|style| self.apply(style));
        ctx.data_mut(|data| data.insert_temp(Id::NULL, self.clone()));
    }

    fn apply(&self, style: &mut Style) {
        let c = &self.palette;
        let radius = self.corner_radius();
        let margin = self.margin();
        let p = self.spacing;

        style.interaction.selectable_labels = false;

        let s = &mut style.spacing;
        s.interact_size.y = self.control_height;
        s.button_padding = vec2(p, 0.0);
        s.item_spacing = vec2(p, p);
        s.icon_spacing = p;
        s.indent = p * 3.0;
        s.menu_spacing = p;
        s.menu_margin = margin;
        s.window_margin = margin;
        s.icon_width = self.control_height * 0.7;
        s.icon_width_inner = s.icon_width * 0.5;
        s.combo_height = self.row_height * 20.0;
        s.tooltip_width = self.tooltip_width;

        style.visuals = if c.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        let v = &mut style.visuals;

        v.panel_fill = c.background;
        v.window_fill = c.surface;
        v.faint_bg_color = c.surface;
        v.extreme_bg_color = c.sunken;
        v.text_edit_bg_color = Some(c.sunken);

        v.window_corner_radius = radius;
        v.menu_corner_radius = radius;
        v.window_stroke = self.divider_stroke();
        v.window_shadow = Shadow::NONE;
        v.popup_shadow = Shadow::NONE;

        v.weak_text_color = Some(c.weak_text);
        v.hyperlink_color = c.accent;
        v.warn_fg_color = c.warning;
        v.error_fg_color = c.danger;

        v.selection.bg_fill = c.selection();
        v.selection.stroke = Stroke::new(1.0, c.on(c.selection()));

        v.button_frame = true;
        v.widgets.noninteractive.bg_stroke = self.divider_stroke();
        v.widgets.noninteractive.fg_stroke.color = c.text;

        for (w, fill) in [
            (&mut v.widgets.inactive, c.control),
            (&mut v.widgets.hovered, c.hovered(c.control)),
            (&mut v.widgets.active, c.active(c.control)),
            (&mut v.widgets.open, c.active(c.control)),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::NONE;
            w.fg_stroke = Stroke::new(1.0, c.text);
            w.corner_radius = radius;
            w.expansion = 0.0;
        }
    }

    pub fn corner_radius(&self) -> CornerRadius {
        CornerRadius::same(self.radius)
    }

    pub fn divider_stroke(&self) -> Stroke {
        Stroke::new(self.divider_width, self.palette.divider)
    }

    pub fn margin(&self) -> Margin {
        Margin::same(Self::to_margin(self.spacing))
    }

    pub fn interact_margin(&self) -> Margin {
        Margin::symmetric(Self::to_margin(self.spacing), 0)
    }

    pub fn frame(&self) -> Frame {
        Frame::new()
            .fill(self.palette.background)
            .inner_margin(self.spacing)
    }

    pub fn style_menu(ui: &mut Ui) {
        let p = Self::of(ui).spacing;
        ui.spacing_mut().button_padding = vec2(p, 0.0);
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "egui margins are i8, theme spacing is tiny"
    )]
    fn to_margin(value: f32) -> i8 {
        value.round() as i8
    }
}
