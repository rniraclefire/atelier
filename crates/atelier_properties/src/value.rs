use egui::{emath::Numeric, *};
use r_engine::{
    Str, Value,
    reflection::{Limits, PropertyInfo},
};
use rbx_dom_weak::types::UDim;

pub struct ValueEditor<'a> {
    value: &'a mut Value,
    property: &'a PropertyInfo,
}

impl<'a> ValueEditor<'a> {
    const FLOAT_DECIMALS: usize = 2;
    const FULL_RANGE_DRAG_PX: f64 = 300.0;

    pub fn new(value: &'a mut Value, property: &'a PropertyInfo) -> Self {
        Self { value, property }
    }

    fn drag<'v, Num: Numeric>(property: &PropertyInfo, v: &'v mut Num) -> DragValue<'v> {
        let drag = DragValue::new(v);
        match property.limits {
            Limits::None => drag,
            Limits::Range(min, max) => drag
                .range(min..=max)
                .speed((max - min) / Self::FULL_RANGE_DRAG_PX),
            Limits::Positive => drag.range(0.0..=f64::INFINITY),
        }
    }

    fn udim<'v>(property: &PropertyInfo, ui: &mut Ui, v: &'v mut UDim) -> Response {
        ui.add(
            Self::drag(property, &mut v.scale)
                .speed(0.005)
                .fixed_decimals(Self::FLOAT_DECIMALS),
        ) | ui.add(
            Self::drag(property, &mut v.offset)
                .speed(1.0)
                .fixed_decimals(0)
                .suffix("px"),
        )
    }

    fn num<'v, Num: Numeric>(property: &PropertyInfo, ui: &mut Ui, v: &'v mut Num) -> Response {
        ui.add(Self::drag(property, v).min_decimals(Self::FLOAT_DECIMALS))
    }
}

impl Widget for ValueEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        match self.value {
            Value::Bool(v) => ui.checkbox(v, ()),

            Value::Number(v) => Self::num(self.property, ui, v),

            Value::Vector2(v) => {
                ui.horizontal(|ui| {
                    ui.weak("XY: ")
                        | Self::num(self.property, ui, &mut v.x)
                        | Self::num(self.property, ui, &mut v.y)
                })
                .inner
            }

            Value::Vector3(v) => {
                ui.horizontal(|ui| {
                    ui.weak("XYZ: ")
                        | Self::num(self.property, ui, &mut v.x)
                        | Self::num(self.property, ui, &mut v.y)
                        | Self::num(self.property, ui, &mut v.z)
                })
                .inner
            }

            Value::UDim(v) => ui.horizontal(|ui| Self::udim(self.property, ui, v)).inner,
            Value::UDim2(v) => {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| ui.weak("X: ") | Self::udim(self.property, ui, &mut v.x))
                        .inner
                        | ui.horizontal(|ui| {
                            ui.weak("Y: ") | Self::udim(self.property, ui, &mut v.x)
                        })
                        .inner
                })
                .inner
            }

            Value::Color3(v) => {
                let mut rgb = [v.r, v.g, v.b];
                let response = ui.color_edit_button_rgb(&mut rgb);
                if response.changed() {
                    [v.r, v.g, v.b] = rgb;
                }
                response
            }

            Value::String(v) => {
                let mut buffer = v.to_str_lossy();
                let response = ui.text_edit_singleline(&mut buffer);
                if response.changed() {
                    *v = Str::new(buffer.as_bytes())
                }
                response
            }

            unknown => ui.weak(format!("{unknown:?}")),
        }
    }
}
