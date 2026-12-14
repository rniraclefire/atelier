mod value;

use std::collections::BTreeMap;

use atelier_core::{Document, Edit};
use egui::*;
use egui_ltreeview::{NodeBuilder, TreeView, TreeViewBuilder, TreeViewState};
use r_engine::{InstanceId, NameId};

use crate::value::ValueEditor;

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Node {
    Category(String),
    Property(NameId),
}

#[derive(Default)]
pub struct Properties {
    tree_state: TreeViewState<Node>,
}

impl Properties {
    pub fn by_categories(
        document: &Document,
        instance_id: InstanceId,
    ) -> BTreeMap<String, Vec<NameId>> {
        let reflection = document.place().reflection();
        let mut by_category: BTreeMap<String, Vec<NameId>> = BTreeMap::new();

        for (_, property_id) in document.place().class(instance_id).properties.iter() {
            let property = reflection.property(*property_id);
            if let Some(category) = property.category()
                && !property.is_deprecated()
                && property.permits.allows("Read")
            {
                by_category
                    .entry(category.into())
                    .or_default()
                    .push(*property_id);
            };
        }

        by_category
    }

    pub fn build_property(
        document: &mut Document,
        instance_id: InstanceId,
        property_id: NameId,
    ) -> NodeBuilder<'_, Node> {
        NodeBuilder::leaf(Node::Property(property_id)).label_ui(move |ui| {
            let edited = {
                let reflection = document.place().reflection();
                let property = reflection.property(property_id);
                let name = property.name;

                if property.read_only {
                    ui.disable();
                }

                ui.label(reflection.name(name));

                let max_rect = ui.max_rect();
                let mut value_ui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_max(
                            pos2(max_rect.left() + max_rect.width() / 2.0, max_rect.top()),
                            max_rect.right_bottom(),
                        ))
                        .layout(Layout::left_to_right(Align::Center)),
                );

                let Some(mut scratch) = document.place().get(instance_id, name) else {
                    return;
                };

                let response = value_ui.add(ValueEditor::new(&mut scratch, property));
                response.changed().then(|| (name, scratch))
            };

            if let Some((name, value)) = edited {
                document.push(Edit::SetProperty {
                    instance_id,
                    name_id: name,
                    value,
                });
            }
        })
    }

    pub fn build(
        document: &mut Document,
        builder: &mut TreeViewBuilder<Node>,
        instance_id: InstanceId,
    ) {
        for (category, properties) in Self::by_categories(document, instance_id) {
            builder.dir(Node::Category(category.to_owned()), category);
            for property_id in properties {
                builder.node(Self::build_property(document, instance_id, property_id));
            }
            builder.close_dir();
        }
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

        ScrollArea::vertical().show(ui, |ui| {
            self.tree_state.set_selected(Vec::new());
            TreeView::new(ui.make_persistent_id("properties"))
                .allow_drag_and_drop(false)
                .allow_multi_selection(false)
                .show_state(ui, &mut self.tree_state, |builder| {
                    Self::build(document, builder, id)
                })
        });
    }
}
