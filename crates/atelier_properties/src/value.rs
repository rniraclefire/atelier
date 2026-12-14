use egui::*;
use r_engine::{
    Value,
    reflection::{Limits, PropertyInfo},
};

pub struct ValueEditor<'a> {
    value: &'a mut Value,
    property: &'a PropertyInfo,
}

impl<'a> ValueEditor<'a> {
    pub fn new(value: &'a mut Value, property: &'a PropertyInfo) -> Self {
        Self { value, property }
    }
}

impl Widget for ValueEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        match self.value {
            Value::Bool(v) => ui.checkbox(v, ()),

            Value::Number(v) => {
                let drag = DragValue::new(v).min_decimals(2);
                ui.add(match self.property.limits {
                    Limits::None => drag,
                    Limits::Range(min, max) => drag.range(min..=max),
                    Limits::Positive => drag.range(0.0..=f64::INFINITY),
                })
            }

            _ => ui.label("Unsupported"),
        }
    }
}
