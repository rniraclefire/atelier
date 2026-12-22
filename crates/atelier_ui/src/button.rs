use atelier_theme::Palette;
use egui::*;

use crate::UiExt;

#[derive(Default, Clone, Copy)]
pub enum ButtonStyle {
    #[default]
    Default,
    Ghost,
    Accent,
    Warning,
    Danger,
}

impl ButtonStyle {
    pub fn fill(self, palette: &Palette) -> Option<Color32> {
        match self {
            Self::Default | Self::Ghost => None,
            Self::Accent => Some(palette.accent()),
            Self::Warning => Some(palette.warning()),
            Self::Danger => Some(palette.danger()),
        }
    }
}

#[derive(Default)]
pub struct Button {
    style: ButtonStyle,
    text: Option<WidgetText>,
}

impl Button {
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    pub fn text(mut self, text: impl Into<WidgetText>) -> Self {
        self.text = Some(text.into());
        self
    }
}

impl Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.theme();
        let palette = &theme.palette;

        ui.scope(|ui| {
            let widgets = &mut ui.visuals_mut().widgets;
            if let Some(fill) = self.style.fill(palette) {
                for (widget, fill) in [
                    (&mut widgets.inactive, fill),
                    (&mut widgets.hovered, palette.hovered(fill)),
                    (&mut widgets.active, palette.active(fill)),
                ] {
                    widget.weak_bg_fill = fill;
                    widget.fg_stroke.color = palette.on(fill);
                }
            }

            let button = egui::Button::new(self.text.unwrap_or_default());
            match self.style {
                ButtonStyle::Ghost => ui.add(button.frame(false)),
                _ => ui.add(button),
            }
        })
        .inner
    }
}
