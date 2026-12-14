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

    pub fn build_property<'a>(
        ctx: &Context,
        document: &'a mut Document,
        instance_id: InstanceId,
        property_id: NameId,
    ) -> NodeBuilder<'a, Node> {
        let height_id = Id::new(("property_height", property_id));
        let height = ctx.data(|d| d.get_temp::<f32>(height_id));

        let mut node = NodeBuilder::leaf(Node::Property(property_id));
        if let Some(height) = height {
            node = node.height(height);
        }

        node.label_ui(move |ui| {
            let edited = {
                let reflection = document.place().reflection();
                let property = reflection.property(property_id);
                let name = property.name;

                if property.read_only {
                    ui.disable();
                }

                let max_rect = ui.max_rect();
                let split = max_rect.left() + max_rect.width() / 2.0;

                let name_ui = UiBuilder::new().max_rect(Rect::from_min_max(
                    max_rect.min,
                    pos2(split, max_rect.bottom()),
                ));
                ui.scope_builder(name_ui, |ui| {
                    ui.add(Label::new(reflection.name(name)).truncate())
                });

                let mut value_ui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_max(
                            pos2(split, max_rect.top()),
                            max_rect.right_bottom(),
                        ))
                        .layout(Layout::left_to_right(Align::Center)),
                );

                let Some(mut scratch) = document.place().get(instance_id, name) else {
                    return;
                };

                let response = value_ui.add(ValueEditor::new(&mut scratch, property));

                let measured = value_ui
                    .min_rect()
                    .height()
                    .max(ui.spacing().interact_size.y);
                if height != Some(measured) {
                    ui.data_mut(|d| d.insert_temp(height_id, measured));
                    ui.ctx().request_discard("property row height changed");
                }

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
        ctx: &Context,
        document: &mut Document,
        builder: &mut TreeViewBuilder<Node>,
        instance_id: InstanceId,
    ) {
        for (category, properties) in Self::by_categories(document, instance_id) {
            builder.dir(Node::Category(category.to_owned()), category);
            for property_id in properties {
                builder.node(Self::build_property(
                    ctx,
                    document,
                    instance_id,
                    property_id,
                ));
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

        let ctx = ui.ctx().clone();

        ScrollArea::vertical().show(ui, |ui| {
            self.tree_state.set_selected(Vec::new());
            TreeView::new(ui.make_persistent_id("properties"))
                .allow_drag_and_drop(false)
                .allow_multi_selection(false)
                .show_state(ui, &mut self.tree_state, |builder| {
                    Self::build(&ctx, document, builder, id)
                })
        });
    }
}
