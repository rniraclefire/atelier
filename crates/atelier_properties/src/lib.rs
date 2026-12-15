mod value;

use std::collections::BTreeMap;

use atelier_core::{Document, Edit};
use atelier_ui::SplitRow;
use egui::*;
use egui_ltreeview::{NodeBuilder, TreeView, TreeViewBuilder, TreeViewState};
use r_engine::{InstanceId, NameId, Str, Value, reflection::Limits};

use crate::value::ValueEditor;

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Node {
    Category(String),
    Property(NameId),
    AttributeHeader,
    Attribute(Str),
}

#[derive(Default)]
pub struct Properties {
    tree_state: TreeViewState<Node>,
}

pub enum Action {
    Copy,
    Paste,
    ResetProperties,
    OpenDocumentation,
    RemoveAttributes,
}

impl Properties {
    pub fn categorize_properties(
        document: &Document,
        instance_id: InstanceId,
    ) -> BTreeMap<String, Vec<NameId>> {
        let reflection = document.place().reflection();
        let mut categorized: BTreeMap<String, Vec<NameId>> = BTreeMap::new();

        for (_, property_id) in document.place().class(instance_id).properties.iter() {
            let property = reflection.property(*property_id);
            if let Some(category) = property.category()
                && !property.is_deprecated()
                && property.permits.allows("Read")
            {
                categorized
                    .entry(category.into())
                    .or_default()
                    .push(*property_id);
            };
        }

        categorized
    }

    pub fn row<'a>(
        ctx: &Context,
        node: Node,
        mut add_contents: impl FnMut(&mut Ui, &mut Ui) + 'a,
    ) -> NodeBuilder<'a, Node> {
        let split_row = SplitRow::new(("property_row", &node));

        let mut builder = NodeBuilder::leaf(node);
        if let Some(height) = split_row.cached_height(ctx) {
            builder = builder.height(height);
        }

        builder.label_ui(move |ui| {
            split_row.show(ui, &mut add_contents);
        })
    }

    pub fn property<'a>(
        ctx: &Context,
        document: &'a mut Document,
        instance_id: InstanceId,
        property_id: NameId,
    ) -> NodeBuilder<'a, Node> {
        Self::row(
            ctx,
            Node::Property(property_id),
            move |name_ui, value_ui| {
                let edited = {
                    let reflection = document.place().reflection();
                    let property = reflection.property(property_id);
                    let name = property.name;

                    if property.read_only {
                        name_ui.disable();
                        value_ui.disable();
                    }

                    name_ui.add(Label::new(reflection.name(name)).truncate());

                    let Some(mut scratch) = document.place().get(instance_id, name) else {
                        return;
                    };

                    let response = value_ui.add(ValueEditor {
                        id: Id::new(("properties", instance_id, property_id)),
                        value: &mut scratch,
                        limits: &property.limits,
                        reflection,
                    });

                    response.changed().then(|| (name, scratch))
                };

                if let Some((name, value)) = edited {
                    document.push(Edit::SetProperty {
                        instance_id,
                        name_id: name,
                        value,
                    });
                }
            },
        )
    }

    pub fn attribute<'a>(
        ctx: &Context,
        document: &'a mut Document,
        instance_id: InstanceId,
        attribute: &'a Str,
        value: &'a Value,
    ) -> NodeBuilder<'a, Node> {
        Self::row(
            ctx,
            Node::Attribute(attribute.clone()),
            move |name_ui, value_ui| {
                name_ui
                    .add(Label::new(attribute.to_string()).truncate())
                    .context_menu(|ui| {
                        if ui.button("Remove").clicked() {
                            // TODO
                        }

                        if ui.button("Reclass").clicked() {
                            // TODO
                        }
                    });

                let mut scratch = value.clone();
                if value_ui
                    .add(ValueEditor {
                        id: Id::new(("attributes", instance_id, attribute.clone())),
                        value: &mut scratch,
                        limits: &Limits::None,
                        reflection: document.place().reflection(),
                    })
                    .changed()
                {
                    document.push(Edit::SetAttribute {
                        id: instance_id,
                        name: attribute.clone(),
                        value: scratch,
                    });
                };
            },
        )
    }

    pub fn build(
        ctx: &Context,
        document: &mut Document,
        builder: &mut TreeViewBuilder<Node>,
        instance_id: InstanceId,
    ) {
        for (category, properties) in Self::categorize_properties(document, instance_id) {
            builder.dir(Node::Category(category.to_owned()), category);
            for property_id in properties {
                builder.node(Self::property(ctx, document, instance_id, property_id));
            }
            builder.close_dir();
        }

        builder.dir(Node::AttributeHeader, "Attributes");
        for (attribute, value) in document.place().attributes(instance_id) {
            builder.node(Self::attribute(
                ctx,
                document,
                instance_id,
                &attribute,
                &value,
            ));
        }
        builder.close_dir();
    }

    pub fn context(ui: &mut Ui) -> Option<Action> {
        let mut action = None;

        if ui.button("Copy").clicked() {
            action = Some(Action::Copy);
        }

        if ui.button("Paste").clicked() {
            action = Some(Action::Paste);
        }

        ui.separator();

        if ui.button("Open Documentation").clicked() {
            action = Some(Action::OpenDocumentation);
        }

        if ui.button("Reset Properties").clicked() {
            action = Some(Action::ResetProperties);
        }

        ui.separator();

        if ui.button("Remove Attributes").clicked() {
            action = Some(Action::RemoveAttributes);
        }

        action
    }

    pub fn show(&mut self, ui: &mut Ui, document: &mut Document) {
        let &[id] = document.selection().ids().iter().as_slice() else {
            ui.centered_and_justified(|ui| {
                ui.weak(if document.selection().is_empty() {
                    "Nothing selected"
                } else {
                    "Multiple selected"
                })
            });

            return;
        };

        let ctx = ui.ctx().clone();

        let mut action = None;

        ScrollArea::vertical().show(ui, |ui| {
            TreeView::new(ui.make_persistent_id("properties"))
                .allow_drag_and_drop(false)
                .fallback_context_menu(|ui, _| action = Self::context(ui))
                .show_state(ui, &mut self.tree_state, |builder| {
                    Self::build(&ctx, document, builder, id)
                })
        });
    }
}
