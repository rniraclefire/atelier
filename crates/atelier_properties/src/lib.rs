use std::{
    collections::{BTreeMap, HashMap},
    ops::Deref,
};

use atelier_core::Document;
use egui::*;
use egui_ltreeview::{TreeView, TreeViewBuilder, TreeViewState};
use r_engine::{InstanceId, NameId, reflection::PropertyInfo};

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
    pub fn collect_properties(
        document: &Document,
        id: InstanceId,
    ) -> BTreeMap<String, Vec<NameId>> {
        let reflection = document.place().reflection();
        let mut by_category: BTreeMap<String, Vec<NameId>> = BTreeMap::new();

        for (_, property_id) in document.place().class(id).properties.iter() {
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

        ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            TreeView::new(ui.make_persistent_id("properties"))
                .allow_drag_and_drop(false)
                .allow_multi_selection(false)
                .show_state(ui, &mut self.tree_state, |builder| {
                    let reflection = document.place().reflection();

                    for (category, properties) in Self::collect_properties(document, id) {
                        builder.dir(Node::Category(category.to_owned()), category);
                        for property in properties {
                            builder.leaf(
                                Node::Property(property),
                                reflection.name(reflection.property(property).name),
                            );
                        }
                        builder.close_dir();
                    }
                })
        });
    }
}
