use std::{cell::RefCell, collections::BTreeMap};

use atelier_document::{Edit, Place};
use atelier_ui::{Search, SplitRow};
use egui::*;
use egui_ltreeview::{NodeBuilder, TreeViewBuilder};
use r_engine::{InstanceId, NameId, Str, Value, reflection::Limits};

use crate::{node::Node, value::ValueEditor};

pub struct Tree<'a> {
    ctx: Context,
    place: &'a Place,
    instance_id: InstanceId,
    filtered: bool,
    categories: BTreeMap<String, Vec<NameId>>,
    attributes: Vec<(Str, Value)>,
    edits: RefCell<Vec<Edit>>,
}

impl<'a> Tree<'a> {
    pub fn new(
        ctx: Context,
        place: &'a Place,
        instance_id: InstanceId,
        mut search: Option<Search>,
    ) -> Self {
        let filtered = search.is_some();
        let categories = Self::categorize(place, instance_id, search.as_mut());
        let attributes = place
            .attributes(instance_id)
            .into_iter()
            .filter(|(name, _)| {
                search
                    .as_mut()
                    .is_none_or(|search| search.matches(&name.to_string()))
            })
            .collect();

        Self {
            ctx,
            place,
            instance_id,
            filtered,
            categories,
            attributes,
            edits: RefCell::default(),
        }
    }

    pub fn is_filtered(&self) -> bool {
        self.filtered
    }

    pub fn into_edits(self) -> Vec<Edit> {
        self.edits.into_inner()
    }

    pub fn build(&self, builder: &mut TreeViewBuilder<'_, Node>) {
        for (category, properties) in &self.categories {
            builder.dir(Node::Category(category.clone()), category.as_str());
            for &property_id in properties {
                builder.node(self.property(property_id));
            }
            builder.close_dir();
        }

        if self.filtered && self.attributes.is_empty() {
            return;
        }

        builder.dir(Node::AttributeHeader, "Attributes");
        for (name, value) in &self.attributes {
            builder.node(self.attribute(name, value));
        }
        builder.close_dir();
    }

    fn categorize(
        place: &Place,
        instance_id: InstanceId,
        mut search: Option<&mut Search>,
    ) -> BTreeMap<String, Vec<NameId>> {
        let reflection = place.reflection();
        let mut categories: BTreeMap<String, Vec<NameId>> = BTreeMap::new();

        for (_, &property_id) in place.class(instance_id).properties.iter() {
            let property = reflection.property(property_id);
            let Some(category) = property.category() else {
                continue;
            };
            if property.is_deprecated() || !property.permits.allows("Read") {
                continue;
            }
            if let Some(search) = search.as_deref_mut()
                && !search.matches(&reflection.name(property.name).to_string())
            {
                continue;
            }

            categories
                .entry(category.to_owned())
                .or_default()
                .push(property_id);
        }

        categories
    }

    fn push(&self, edit: Edit) {
        self.edits.borrow_mut().push(edit);
    }

    fn row<'b>(
        &self,
        node: Node,
        mut add_contents: impl FnMut(&mut Ui, &mut Ui) + 'b,
    ) -> NodeBuilder<'b, Node> {
        let split_row = SplitRow::new(("property_row", &node));

        let mut builder = NodeBuilder::leaf(node);
        if let Some(height) = split_row.cached_height(&self.ctx) {
            builder = builder.height(height);
        }

        builder.label_ui(move |ui| {
            split_row.show(ui, &mut add_contents);
        })
    }

    fn property(&self, property_id: NameId) -> NodeBuilder<'_, Node> {
        self.row(Node::Property(property_id), move |name_ui, value_ui| {
            let reflection = self.place.reflection();
            let property = reflection.property(property_id);

            if property.read_only {
                name_ui.disable();
                value_ui.disable();
            }

            name_ui.add(Label::new(reflection.name(property.name)).truncate());

            let Some(mut scratch) = self.place.get(self.instance_id, property.name) else {
                return;
            };

            let response = value_ui.add(ValueEditor {
                id: Id::new(("properties", self.instance_id, property_id)),
                value: &mut scratch,
                limits: &property.limits,
                reflection,
            });

            if response.changed() {
                self.push(Edit::SetProperty {
                    instance_id: self.instance_id,
                    name_id: property.name,
                    value: scratch,
                });
            }
        })
    }

    fn attribute<'b>(&'b self, name: &'b Str, value: &'b Value) -> NodeBuilder<'b, Node> {
        self.row(Node::Attribute(name.clone()), move |name_ui, value_ui| {
            name_ui.add(Label::new(name.to_string()).truncate());

            let mut scratch = value.clone();
            let response = value_ui.add(ValueEditor {
                id: Id::new(("attributes", self.instance_id, name.clone())),
                value: &mut scratch,
                limits: &Limits::None,
                reflection: self.place.reflection(),
            });

            if response.changed() {
                self.push(Edit::SetAttribute {
                    id: self.instance_id,
                    name: name.clone(),
                    value: scratch,
                });
            }
        })
    }
}
