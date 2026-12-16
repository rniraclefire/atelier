use egui::*;

use crate::Theme;

pub struct TextField<'a> {
    text: &'a mut String,
    hint: WidgetText,
    min_width: f32,
}

impl<'a> TextField<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            hint: WidgetText::default(),
            min_width: 0.0,
        }
    }

    pub fn hint(mut self, hint: impl Into<WidgetText>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = min_width;
        self
    }
}

impl Widget for TextField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        TextEdit::singleline(self.text)
            .hint_text(self.hint)
            .min_size(vec2(self.min_width, theme.control_height))
            .vertical_align(Align::Center)
            .margin(theme.interact_margin())
            .show(ui)
            .response
    }
}
