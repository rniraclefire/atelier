use atelier_theme::Theme;
use egui::*;

pub trait UiExt {
    fn ui(&self) -> &Ui;
    fn ui_mut(&mut self) -> &mut Ui;

    fn theme(&self) -> Theme {
        Theme::of(self.ui())
    }

    fn use_compact_spacing(&mut self) {
        self.ui_mut().spacing_mut().item_spacing.y = 0.0;
    }

    fn use_menu_spacing(&mut self) {
        self.ui_mut().spacing_mut().item_spacing.y = 0.0;
        self.ui_mut().spacing_mut().button_padding.x = self.theme().metrics.control_padding;
    }

    fn use_popup_width(&mut self) {
        let width = self.theme().metrics.popup_width;
        self.ui_mut().set_width(width);
    }

    fn right_aligned<R>(&mut self, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
        self.ui_mut().with_layout(Layout::right_to_left(Align::Center), add_contents).inner
    }

    fn add_gap(&mut self) {
        let gap = self.theme().metrics.gap;
        self.ui_mut().add_space(gap);
    }

    fn text_field<'t>(
        &self,
        text: &'t mut dyn TextBuffer,
        hint: impl Into<WidgetText>,
    ) -> TextEdit<'t> {
        let theme = self.theme();
        TextEdit::singleline(text)
            .hint_text(hint)
            .vertical_align(Align::Center)
            .margin(theme.metrics.control_margin())
            .min_size(vec2(0.0, theme.metrics.control_height))
    }

    fn full_text_field<'t>(
        &self,
        text: &'t mut dyn TextBuffer,
        hint: impl Into<WidgetText>,
    ) -> TextEdit<'t> {
        let theme = self.theme();
        self.text_field(text, hint)
            .min_size(vec2(self.ui().available_width(), theme.metrics.control_height))
    }

    fn add_text_field(
        &mut self,
        text: &mut dyn TextBuffer,
        hint: impl Into<WidgetText>,
    ) -> Response {
        let field = self.text_field(text, hint);
        self.ui_mut().add(field)
    }

    fn add_full_text_field(
        &mut self,
        text: &mut dyn TextBuffer,
        hint: impl Into<WidgetText>,
    ) -> Response {
        let field = self.full_text_field(text, hint);
        self.ui_mut().add(field)
    }

    fn add_danger(&mut self, text: impl Into<String>) -> Response {
        let color = self.theme().palette.danger();
        self.ui_mut().label(RichText::new(text).color(color))
    }

    fn add_warning(&mut self, text: impl Into<String>) -> Response {
        let color = self.theme().palette.warning();
        self.ui_mut().label(RichText::new(text).color(color))
    }
}

impl UiExt for Ui {
    fn ui(&self) -> &Ui {
        self
    }

    fn ui_mut(&mut self) -> &mut Ui {
        self
    }
}
