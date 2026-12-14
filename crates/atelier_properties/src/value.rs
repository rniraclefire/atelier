use egui::{emath::Numeric, *};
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

    fn drag<'v, Num: Numeric>(property: &PropertyInfo, v: &'v mut Num) -> DragValue<'v> {
        let drag = DragValue::new(v).min_decimals(2);
        match property.limits {
            Limits::None => drag,
            Limits::Range(min, max) => drag.range(min..=max),
            Limits::Positive => drag.range(0.0..=f64::INFINITY),
        }
    }
}

impl Widget for ValueEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        match self.value {
            Value::Bool(v) => ui.checkbox(v, ()),

            Value::Number(v) => ui.add(Self::drag(self.property, v)),

            Value::Vector2(v) => {
                ui.horizontal(|ui| {
                    ui.add(Self::drag(self.property, &mut v.x).prefix("X: "))
                        | ui.add(Self::drag(self.property, &mut v.y).prefix("Y: "))
                })
                .inner
            }

            Value::Vector3(v) => {
                ui.horizontal(|ui| {
                    ui.add(Self::drag(self.property, &mut v.x).prefix("X: "))
                        | ui.add(Self::drag(self.property, &mut v.y).prefix("Y: "))
                        | ui.add(Self::drag(self.property, &mut v.z).prefix("Z: "))
                })
                .inner
            }

            _ => ui.label("Unsupported"),
        }
    }
}
