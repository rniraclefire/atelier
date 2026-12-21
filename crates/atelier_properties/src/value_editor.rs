use std::rc::Rc;

use atelier_document::REFLECTION;
use atelier_session::Session;
use atelier_ui::{BrickColorButton, ColorButton, Theme};
use egui::{emath::Numeric, *};
use glam::{Affine3A, Mat3, Vec3};
use r_engine::{Str, Value, reflection::Limits, value::ContentValue, world::frame};
use rbx_dom_weak::types::Variant;

#[derive(Clone, Copy)]
pub struct ValueEditor<'a> {
    pub id: Id,
    pub limits: &'a Limits,
    pub mixed: bool,
    pub session: &'a Session,
}

impl ValueEditor<'_> {
    const CONTENT_HINT: &'static str = "rbxassetid://";
    const MAX_DECIMALS: usize = 3;
    const MIXED: &'static str = "—";
    const RANGE_STEPS: f64 = 100.0;
    const SPEED: f64 = 0.1;

    pub fn show(self, ui: &mut Ui, value: &mut Value) -> Response {
        match value {
            Value::Bool(current) => {
                ui.add(Checkbox::without_text(current).indeterminate(self.mixed))
            }

            Value::Color3(current) => {
                let mut rgb = [current.r, current.g, current.b];

                let response =
                    ui.add(ColorButton::new(self.id, &mut rgb).indeterminate(self.mixed));

                if response.changed() {
                    [current.r, current.g, current.b] = rgb;
                }

                response
            }

            Value::Content(current) => match &**current {
                ContentValue::None | ContentValue::Uri(_) => {
                    let mut buffer = if self.mixed {
                        String::new()
                    } else {
                        current.uri().map(ToString::to_string).unwrap_or_default()
                    };

                    let mut response = ui.add(
                        TextEdit::singleline(&mut buffer)
                            .hint_text(Self::CONTENT_HINT)
                            .margin(Theme::of(ui).margin()),
                    );

                    if response.changed() {
                        *current = Rc::new(Self::content(buffer.trim()));
                    }

                    let is_asset_id =
                        !buffer.is_empty() && buffer.bytes().all(|byte| byte.is_ascii_digit());

                    if response.lost_focus() && is_asset_id {
                        *current = Rc::new(ContentValue::Uri(Str::from(
                            format!("{}{buffer}", Self::CONTENT_HINT).as_str(),
                        )));
                        response.mark_changed();
                    }

                    response
                }

                ContentValue::Object(_) => ui.weak("Object"),
                ContentValue::Opaque(..) => ui.weak("Opaque"),
            },

            Value::EnumItem(current) => {
                let item_info = REFLECTION.enum_item_info(*current);
                let mut previous_item = if self.mixed { None } else { Some(*current) };
                let mut next_item = None;

                let InnerResponse { mut response, .. } = ComboBox::from_id_salt(self.id)
                    .selected_text(if self.mixed { Self::MIXED } else { &item_info.name })
                    .show_ui(ui, |ui| {
                        Theme::style_menu(ui);
                        for enum_item in REFLECTION.enum_items_of(item_info.enum_type) {
                            let response = ui.selectable_value(
                                &mut previous_item,
                                Some(enum_item.id),
                                &enum_item.name,
                            );

                            if response.clicked() {
                                next_item = Some(enum_item.id);
                            };
                        }
                    });

                if let Some(next) = next_item {
                    *current = next;
                    response.mark_changed();
                }

                response
            }

            Value::Number(current) => self.add_mixed(ui, self.drag(current)),

            Value::NumberRange(current) => {
                let min_range = f32::MIN..=current.max;
                let max_range = current.min..=f32::MAX;

                self.add_mixed(ui, self.drag(&mut current.min).range(min_range))
                    | ui.weak("→")
                    | self.add_mixed(ui, self.drag(&mut current.max).range(max_range))
            }

            Value::String(current) => {
                let (mut buffer, hint) = if self.mixed {
                    (String::new(), Self::MIXED)
                } else {
                    (current.to_string(), "")
                };

                let response = ui.add(
                    TextEdit::singleline(&mut buffer)
                        .margin(Theme::of(ui).margin())
                        .hint_text(hint),
                );

                if response.changed() {
                    *current = Str::new(buffer.as_bytes());
                }

                response
            }

            Value::UDim(current) => self.rows(ui, [[
                self.drag(&mut current.scale),
                self.drag(&mut current.offset).max_decimals(0).suffix("px"),
            ]]),

            Value::UDim2(current) => self.rows(ui, [
                [
                    self.drag(&mut current.x.scale),
                    self.drag(&mut current.x.offset).max_decimals(0).suffix("px"),
                ],
                [
                    self.drag(&mut current.y.scale),
                    self.drag(&mut current.y.offset).max_decimals(0).suffix("px"),
                ],
            ]),

            Value::Vector2(current) => {
                self.rows(ui, [[self.drag(&mut current.x), self.drag(&mut current.y)]])
            }

            Value::Vector3(current) => self.rows(ui, [[
                self.drag(&mut current.x),
                self.drag(&mut current.y),
                self.drag(&mut current.z),
            ]]),

            Value::Dom(current) => match Rc::make_mut(current) {
                Variant::BrickColor(current) => {
                    BrickColorButton::new(self.id, current).indeterminate(self.mixed).ui(ui)
                }

                Variant::CFrame(current) => {
                    let affine = frame::to_affine(current);
                    let mut position = Vec3::from(affine.translation).to_array();
                    let mut rotation = frame::orientation(&Mat3::from(affine.matrix3)).to_array();

                    let response = self.rows(ui, [
                        position.each_mut().map(|v| self.drag(v)),
                        rotation.each_mut().map(|v| self.drag(v).suffix("°")),
                    ]);

                    if response.changed() {
                        let matrix = frame::from_orientation(Vec3::from_array(rotation));
                        let translation = Vec3::from_array(position);
                        *value = frame::cframe_value(&Affine3A::from_mat3_translation(
                            matrix,
                            translation,
                        ));
                    }

                    response
                }

                unsupported => ui.weak(format!("{unsupported:?}")),
            },

            unsupported => ui.weak(format!("{unsupported:?}")),
        }
    }

    fn drag<N: Numeric>(self, value: &mut N) -> DragValue<'_> {
        let drag = DragValue::new(value).max_decimals(Self::MAX_DECIMALS);
        match self.limits {
            Limits::None => drag.speed(Self::SPEED),
            Limits::Positive => drag.speed(Self::SPEED).range(0.0..=f64::INFINITY),
            Limits::Range(min, max) => {
                drag.speed((max - min) / Self::RANGE_STEPS).range(*min..=*max)
            }
        }
    }

    fn add_mixed(self, ui: &mut Ui, field: DragValue<'_>) -> Response {
        ui.add(if self.mixed {
            field.prefix("").suffix("").custom_formatter(|_, _| Self::MIXED.to_owned())
        } else {
            field
        })
    }

    // Rust demon
    fn rows<const R: usize, const C: usize>(
        &self,
        ui: &mut Ui,
        rows: [[DragValue; C]; R],
    ) -> Response {
        ui.vertical(|ui| {
            rows.into_iter()
                .map(|fields| {
                    ui.horizontal(|ui| {
                        fields
                            .into_iter()
                            .map(|field| self.add_mixed(ui, field))
                            .reduce(|acc, e| acc | e)
                            .expect("at least one element per row")
                    })
                    .inner
                })
                .reduce(|acc, e| acc | e)
                .expect("at least one row")
        })
        .inner
    }

    fn content(text: &str) -> ContentValue {
        if text.is_empty() { ContentValue::None } else { ContentValue::Uri(Str::from(text)) }
    }
}
