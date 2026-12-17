use std::rc::Rc;

use atelier_ui::{ColorButton, Theme};
use egui::{emath::Numeric, *};
use r_engine::{
    Reflection, Str, Value,
    reflection::{EnumItemInfo, Limits},
};
use rbx_dom_weak::types::{Matrix3, UDim, Variant, Vector3};

pub struct ValueEditor<'a> {
    pub id: Id,
    pub value: &'a mut Value,
    pub limits: &'a Limits,
    pub reflection: &'a Reflection,
}

impl Widget for ValueEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self {
            id,
            value,
            limits,
            reflection,
        } = self;

        match value {
            Value::Bool(checked) => ui.add(Checkbox::without_text(checked)),

            Value::Number(number) => Self::number_field(ui, limits, number),

            Value::Vector2(vector) => Self::labeled_row(ui, "XY:", |ui| {
                Self::number_field(ui, limits, &mut vector.x)
                    | Self::number_field(ui, limits, &mut vector.y)
            }),

            Value::Vector3(vector) => Self::labeled_row(ui, "XYZ:", |ui| {
                Self::number_field(ui, limits, &mut vector.x)
                    | Self::number_field(ui, limits, &mut vector.y)
                    | Self::number_field(ui, limits, &mut vector.z)
            }),

            Value::UDim(udim) => Self::udim_fields(ui, limits, udim),

            Value::UDim2(udim2) => Self::labeled_grid(ui, id, |ui| {
                Self::grid_row(ui, "X:", |ui| Self::udim_fields(ui, limits, &mut udim2.x))
                    | Self::grid_row(ui, "Y:", |ui| Self::udim_fields(ui, limits, &mut udim2.y))
            }),

            Value::Rect(rect) => Self::labeled_grid(ui, id, |ui| {
                Self::grid_row(ui, "Min:", |ui| {
                    ui.add(Self::drag_value(limits, &mut rect.min.x))
                        | ui.add(Self::drag_value(limits, &mut rect.min.y))
                }) | Self::grid_row(ui, "Max:", |ui| {
                    ui.add(Self::drag_value(limits, &mut rect.max.x))
                        | ui.add(Self::drag_value(limits, &mut rect.max.y))
                })
            }),

            Value::Color3(color) => {
                let mut rgb = [color.r, color.g, color.b];
                let response = ui.add(ColorButton::new(id, &mut rgb));
                if response.changed() {
                    [color.r, color.g, color.b] = rgb;
                }
                response
            }

            Value::String(string) => {
                let mut text = string.to_str_lossy().to_string();

                let response =
                    ui.add(TextEdit::singleline(&mut text).margin(Theme::of(ui).margin()));

                if response.changed() {
                    *string = Str::new(text.as_bytes());
                }

                response
            }

            Value::EnumItem(selected) => {
                let selected_info = &reflection.enum_item_info(*selected);
                let enum_info = &reflection.enums[selected_info.enum_type as usize];

                let mut combo = ComboBox::new(id, "")
                    .selected_text(&selected_info.name)
                    .show_ui(ui, |ui| {
                        Theme::style_menu(ui);
                        for item in &enum_info.items {
                            let EnumItemInfo { name, .. } = &reflection.enum_item_info(*item);
                            if ui.selectable_label(item == selected, name).clicked() {
                                return Some(item);
                            }
                        }
                        None
                    });

                if let Some(picked) = combo.inner.flatten() {
                    *selected = *picked;
                    combo.response.mark_changed();
                }

                combo.response
            }

            Value::NumberRange(range) => Self::labeled_grid(ui, id, |ui| {
                Self::grid_row(ui, "Min:", |ui| {
                    ui.add(Self::drag_value(limits, &mut range.min).range(f32::MIN..=range.max))
                }) | Self::grid_row(ui, "Max:", |ui| {
                    ui.add(Self::drag_value(limits, &mut range.max).range(range.min..=f32::MAX))
                })
            }),

            Value::Dom(dom) => match Rc::make_mut(dom) {
                Variant::CFrame(cframe) => Self::labeled_grid(ui, id, |ui| {
                    Self::grid_row(ui, "Pos:", |ui| {
                        Self::number_field(ui, limits, &mut cframe.position.x)
                            | Self::number_field(ui, limits, &mut cframe.position.y)
                            | Self::number_field(ui, limits, &mut cframe.position.z)
                    }) | Self::grid_row(ui, "Rot:", |ui| {
                        let mut orientation = Self::orientation_degrees(&cframe.orientation);
                        let response = Self::number_field(ui, limits, &mut orientation.x)
                            | Self::number_field(ui, limits, &mut orientation.y)
                            | Self::number_field(ui, limits, &mut orientation.z);
                        if response.changed() {
                            cframe.orientation = Self::orientation_from_degrees(orientation);
                        }
                        response
                    })
                }),

                unsupported => ui.weak(format!("{unsupported:?}")),
            },

            unsupported => ui.weak(format!("{unsupported:?}")),
        }
    }
}

impl<'a> ValueEditor<'a> {
    const DEFAULT_DRAG_SPEED: f32 = 0.005;
    const DISPLAY_DECIMALS: usize = 2;
    const PIXELS_PER_FULL_RANGE: f64 = 300.0;

    fn drag_value<'v, Num: Numeric>(limits: &Limits, number: &'v mut Num) -> DragValue<'v> {
        let drag = DragValue::new(number);
        match limits {
            Limits::None => drag.speed(Self::DEFAULT_DRAG_SPEED),
            Limits::Positive => drag.range(0.0..=f64::INFINITY),
            Limits::Range(min, max) => drag
                .range(*min..=*max)
                .speed((max - min) / Self::PIXELS_PER_FULL_RANGE),
        }
    }

    fn number_field<Num: Numeric>(ui: &mut Ui, limits: &Limits, number: &mut Num) -> Response {
        ui.add(Self::drag_value(limits, number).min_decimals(Self::DISPLAY_DECIMALS))
    }

    fn udim_fields(ui: &mut Ui, limits: &Limits, udim: &mut UDim) -> Response {
        let scale =
            Self::drag_value(limits, &mut udim.scale).fixed_decimals(Self::DISPLAY_DECIMALS);

        let offset = Self::drag_value(limits, &mut udim.offset)
            .speed(1.0)
            .fixed_decimals(0)
            .suffix("px");

        ui.add(scale) | ui.add(offset)
    }

    fn labeled_row(
        ui: &mut Ui,
        label: &str,
        add_contents: impl FnOnce(&mut Ui) -> Response,
    ) -> Response {
        ui.horizontal(|ui| ui.weak(label) | add_contents(ui)).inner
    }

    fn labeled_grid(ui: &mut Ui, id: Id, add_rows: impl FnOnce(&mut Ui) -> Response) -> Response {
        let Theme { spacing, .. } = Theme::of(ui);
        ui.allocate_ui_with_layout(ui.available_size(), Layout::top_down(Align::Min), |ui| {
            Grid::new(id.with("labeled_grid"))
                .num_columns(2)
                .min_col_width(0.0)
                .spacing(vec2(spacing, spacing))
                .show(ui, add_rows)
                .inner
        })
        .inner
    }

    fn grid_row(
        ui: &mut Ui,
        label: &str,
        add_contents: impl FnOnce(&mut Ui) -> Response,
    ) -> Response {
        let label = ui.weak(label);
        let contents = ui.horizontal(add_contents).inner;
        ui.end_row();
        label | contents
    }

    fn orientation_degrees(m: &Matrix3) -> glam::Vec3 {
        let row = |v: &Vector3| glam::Vec3::new(v.x, v.y, v.z);
        let mat = glam::Mat3::from_cols(row(&m.x), row(&m.y), row(&m.z)).transpose();
        let (y, x, z) = mat.to_euler(glam::EulerRot::YXZ);
        glam::Vec3::new(x, y, z).map(f32::to_degrees)
    }

    fn orientation_from_degrees(degrees: glam::Vec3) -> Matrix3 {
        let r = degrees.map(f32::to_radians);
        let mat = glam::Mat3::from_euler(glam::EulerRot::YXZ, r.y, r.x, r.z).transpose();
        let row = |v: glam::Vec3| Vector3::new(v.x, v.y, v.z);
        Matrix3::new(row(mat.x_axis), row(mat.y_axis), row(mat.z_axis))
    }
}
