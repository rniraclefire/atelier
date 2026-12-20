use atelier_document::REFLECTION;
use atelier_ui::{ColorButton, Theme};
use egui::{emath::Numeric, *};
use r_engine::{
    Str, Value,
    reflection::{Limits, PropertyInfo},
};

pub struct ValueEditor<'a> {
    pub id: Id,
    pub value: &'a mut Value,
    pub info: &'static PropertyInfo,
    pub mixed: bool,
}

impl Widget for ValueEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self {
            id,
            value,
            info,
            mixed,
        } = self;

        match value {
            Value::Bool(current) => ui.add(Checkbox::without_text(current).indeterminate(mixed)),

            Value::Color3(current) => {
                let mut rgb = [current.r, current.g, current.b];
                let response = ui.add(ColorButton::new(id, &mut rgb));
                if response.changed() {
                    [current.r, current.g, current.b] = rgb;
                }
                response
            }

            unsupported => ui.weak(format!("{unsupported:?}")),
        }
    }
}
