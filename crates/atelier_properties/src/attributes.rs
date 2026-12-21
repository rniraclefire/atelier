use std::{collections::BTreeMap, rc::Rc};

use atelier_document::{Edit, REFLECTION};
use atelier_session::Session;
use atelier_ui::{AnchoredPopup, Button, SplitRow, Theme};
use egui::*;
use egui_ltreeview::{NodeBuilder, TreeViewBuilder};
use r_engine::{InstanceId, Str, Value, reflection::Limits, value::FontValue};
use rbx_dom_weak::types::*;

use crate::{
    Node,
    model::{Merge, Shared},
    value_editor::ValueEditor,
};

pub struct AttributeView(pub BTreeMap<String, Shared<Value>>);

impl AttributeView {
    pub fn new(session: &Session, selection: &[InstanceId]) -> Self {
        let mut merge = Merge::default();
        let place = session.document.place();
        for &id in selection {
            for (name, value) in place.attributes(id) {
                merge.add(name.to_string(), value);
            }
        }
        Self(merge.finish(selection.len()))
    }

    pub fn build(
        self,
        builder: &mut TreeViewBuilder<Node>,
        session: &mut Session,
        creator: &mut AttributeCreator,
    ) {
        builder.node(Self::build_header(creator));

        for (name, shared) in &self.0 {
            let mut changed = None;
            builder.node(Self::build_row(name, shared, &mut changed, session));

            if let Some(value) = changed {
                session.document.push(Edit::Batch(
                    session
                        .document
                        .selection()
                        .iter()
                        .map(|&id| Edit::SetAttribute {
                            id,
                            name: Str::new(name.as_bytes()),
                            value: value.clone(),
                        })
                        .collect(),
                ));
            }
        }

        builder.close_dir();
    }

    fn build_header(creator: &mut AttributeCreator) -> NodeBuilder<'_, Node> {
        NodeBuilder::dir(Node::Attributes).label_ui(|ui| {
            ui.label("Attributes");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(Theme::of(ui).spacing);
                creator.show(ui);
            });
        })
    }

    fn build_row<'a>(
        name: &'a str,
        shared: &'a Shared<Value>,
        changed: &'a mut Option<Value>,
        session: &'a Session,
    ) -> NodeBuilder<'a, Node> {
        NodeBuilder::leaf(Node::Attribute(name.to_owned())).label_ui(move |ui| {
            SplitRow::new(name).show(ui, |name_ui, value_ui| {
                name_ui.add(Label::new(name).truncate());

                let mut value = shared.values[0].clone();
                let response = ValueEditor {
                    id: value_ui.make_persistent_id(name),
                    limits: &Limits::None,
                    mixed: shared.mixed(),
                    session,
                }
                .show(value_ui, &mut value);

                if response.changed() {
                    *changed = Some(value);
                }
            });
        })
    }
}

#[derive(Default)]
pub struct AttributeCreator {
    pub name: String,
    pub kind: AttributeKind,
    pub submitted: bool,
}

impl AttributeCreator {
    pub fn show(&mut self, ui: &mut Ui) {
        let theme = Theme::of(ui);

        AnchoredPopup::new(Id::new("attribute_creator")).show(&ui.button("New"), |ui| {
            ui.set_width(theme.popup_width);

            SplitRow::new("attributes_creator_name").show(ui, |name_ui, value_ui| {
                name_ui.label("Name");
                value_ui.add(
                    TextEdit::singleline(&mut self.name)
                        .hint_text("Attribute")
                        .margin(theme.spacing),
                );
            });

            SplitRow::new("attributes_creator_type").show(ui, |name_ui, value_ui| {
                name_ui.label("Type");
                ComboBox::from_id_salt("attributes_creator_type")
                    .selected_text(self.kind.label())
                    .show_ui(value_ui, |ui| {
                        Theme::style_menu(ui);
                        for kind in AttributeKind::ALL {
                            ui.selectable_value(&mut self.kind, kind, kind.label());
                        }
                    });
            });

            let error = r_engine::lua::instance::attribute_name_error(self.name.as_bytes())
                .filter(|_| !self.name.is_empty());

            if let Some(message) = &error {
                ui.add(
                    Label::new(
                        RichText::new(String::from_utf8_lossy(message)).color(theme.palette.danger),
                    )
                    .wrap(),
                );
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let valid = error.is_none() && !self.name.is_empty();
                if ui.add_enabled(valid, Button::default().text("Create")).clicked() {
                    self.submitted = true;
                    ui.close();
                }

                if ui.add(Button::default().text("Cancel")).clicked() {
                    ui.close();
                }
            });
        });
    }
}

#[derive(Default, Debug, Copy, Clone, PartialEq, Eq)]
pub enum AttributeKind {
    #[default]
    Boolean,
    BrickColor,
    CFrame,
    Color3,
    ColorSequence,
    Font,
    Instance,
    Number,
    NumberSequence,
    Rect,
    String,
    UDim,
    UDim2,
    Vector2,
    Vector3,
}

impl AttributeKind {
    pub const ALL: [Self; 15] = [
        Self::Boolean,
        Self::BrickColor,
        Self::CFrame,
        Self::Color3,
        Self::ColorSequence,
        Self::Font,
        Self::Instance,
        Self::Number,
        Self::NumberSequence,
        Self::Rect,
        Self::String,
        Self::UDim,
        Self::UDim2,
        Self::Vector2,
        Self::Vector3,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Boolean => "Boolean",
            Self::BrickColor => "BrickColor",
            Self::CFrame => "CFrame",
            Self::Color3 => "Color3",
            Self::ColorSequence => "ColorSequence",
            Self::Font => "Font",
            Self::Instance => "Instance",
            Self::Number => "Number",
            Self::NumberSequence => "NumberSequence",
            Self::Rect => "Rect",
            Self::String => "String",
            Self::UDim => "UDim",
            Self::UDim2 => "UDim2",
            Self::Vector2 => "Vector2",
            Self::Vector3 => "Vector3",
        }
    }

    // FUCK YOU
    pub fn value(self) -> Value {
        match self {
            Self::Boolean => Value::Bool(false),
            Self::BrickColor => {
                Value::Dom(Rc::new(Variant::BrickColor(BrickColor::MediumStoneGrey)))
            }
            Self::CFrame => Value::Dom(Rc::new(Variant::CFrame(CFrame::identity()))),
            Self::Color3 => Value::Color3(Color3::new(1.0, 1.0, 1.0)),
            Self::ColorSequence => Value::ColorSequence(Rc::new(ColorSequence {
                keypoints: vec![
                    ColorSequenceKeypoint::new(0.0, Color3::new(1.0, 1.0, 1.0)),
                    ColorSequenceKeypoint::new(1.0, Color3::new(1.0, 1.0, 1.0)),
                ],
            })),
            Self::Font => Value::Font(Rc::new(FontValue {
                family: "Source Sans Pro".into(),
                weight: REFLECTION
                    .enum_item("FontWeight", "Regular")
                    .expect("FontWeight.Regular exists"),
                style: REFLECTION
                    .enum_item("FontStyle", "Regular")
                    .expect("FontStyle.Regular exists"),
            })),
            Self::Instance => Value::NoInstance,
            Self::Number => Value::Number(0.0),
            Self::NumberSequence => Value::NumberSequence(Rc::new(NumberSequence {
                keypoints: vec![
                    NumberSequenceKeypoint::new(0.0, 1.0, 0.0),
                    NumberSequenceKeypoint::new(1.0, 1.0, 0.0),
                ],
            })),
            Self::Rect => Value::Rect(rbx_dom_weak::types::Rect::new(
                Vector2::new(0.0, 0.0),
                Vector2::new(0.0, 0.0),
            )),
            Self::String => Value::String(Str::new(&[])),
            Self::UDim => Value::UDim(UDim::new(0.0, 0)),
            Self::UDim2 => Value::UDim2(UDim2::new(UDim::new(0.0, 0), UDim::new(0.0, 0))),
            Self::Vector2 => Value::Vector2(Vector2::new(0.0, 0.0)),
            Self::Vector3 => Value::Vector3(Vector3::new(0.0, 0.0, 0.0)),
        }
    }
}
