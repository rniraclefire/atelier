use std::collections::BTreeMap;

use atelier_document::REFLECTION;
use atelier_session::Session;
use atelier_ui::{SplitRow, Theme};
use egui::*;
use egui_ltreeview::{NodeBuilder, TreeViewBuilder};
use r_engine::{InstanceId, Value, reflection::PropertyInfo};

use crate::{
    Node,
    model::{Merge, Shared},
};

pub struct PropertyView {
    pub categories: BTreeMap<String, BTreeMap<String, PropertyRow>>,
}

impl PropertyView {
    pub fn new(session: &Session, selection: &[InstanceId]) -> Self {
        let mut merge = Merge::default();
        let mut infos = BTreeMap::new();
        let place = session.document.place();

        for &id in selection {
            for (&name_id, &index) in &place.class_of(id).properties {
                let property = REFLECTION.property(index);

                if property.is_deprecated() {
                    continue;
                }

                let Some(category) = property.category() else {
                    continue;
                };

                let Some(value) = place.get(id, name_id) else {
                    continue;
                };

                let key = (category.to_owned(), REFLECTION.name(name_id).to_owned());
                infos.entry(key.clone()).or_insert(property);
                merge.add(key, value);
            }
        }

        let mut categories: BTreeMap<String, BTreeMap<_, _>> = BTreeMap::new();
        for (key, value) in merge.finish(selection.len()) {
            let Some(info) = infos.remove(&key) else {
                continue;
            };
            let (category, name) = key;
            categories
                .entry(category)
                .or_default()
                .insert(name, PropertyRow { info, value });
        }

        Self { categories }
    }

    pub fn build(self, builder: &mut TreeViewBuilder<Node>) {
        for (category, properties) in &self.categories {
            builder.dir(Node::Category(category.to_owned()), category);

            for (name, row) in properties {
                builder.node(
                    NodeBuilder::leaf(Node::Property(name.to_owned()))
                        .context_menu(|ui| row.show_context_menu(ui))
                        .label_ui(|ui| {
                            ui.add(row);
                        }),
                );
            }

            builder.close_dir();
        }
    }
}

pub struct PropertyRow {
    pub info: &'static PropertyInfo,
    pub value: Shared<Value>,
}

impl PropertyRow {
    pub fn show_context_menu(&self, ui: &mut Ui) {
        Theme::style_menu(ui);

        let owner = REFLECTION.class(self.info.owner);
        let name = REFLECTION.name(self.info.name);

        if ui.button("Open Creator Hub").clicked() {
            let url = format!(
                "https://create.roblox.com/docs/reference/engine/classes/{}#{}",
                owner.name, name
            );
            ui.ctx().open_url(OpenUrl::new_tab(url));
        };

        if ui.button("Open API Reference").clicked() {
            let url = format!(
                "https://robloxapi.github.io/ref/class/{}.html#member-{}",
                owner.name, name
            );
            ui.ctx().open_url(OpenUrl::new_tab(url));
        };
    }
}

impl Widget for &PropertyRow {
    fn ui(self, ui: &mut Ui) -> Response {
        let name = REFLECTION.name(self.info.name);
        SplitRow::new(self.info.name)
            .show(ui, |name_ui, value_ui| {
                if self.info.read_only {
                    name_ui.disable();
                    value_ui.disable();
                }

                name_ui.add(Label::new(name).truncate());

                value_ui.weak(format!("{:?}", self.value));
            })
            .response
    }
}
