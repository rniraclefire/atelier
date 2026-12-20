use std::collections::BTreeMap;

use atelier_document::{Edit, REFLECTION};
use atelier_session::Session;
use atelier_ui::SplitRow;
use egui::*;
use egui_ltreeview::{NodeBuilder, TreeViewBuilder};
use r_engine::{InstanceId, Value, reflection::PropertyInfo};

use crate::{
    Node,
    model::{Merge, Shared},
    value_editor::ValueEditor,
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

    pub fn build(
        mut self,
        builder: &mut TreeViewBuilder<Node>,
        session: &mut Session,
        ctx: &Context,
    ) {
        for (category, rows) in &mut self.categories {
            builder.dir(Node::Category(category.to_owned()), category);

            for (name, row) in rows.iter_mut() {
                let info = row.info;
                let height = SplitRow::new(info.name).cached_height(ctx);
                let mut changed = false;

                let mut node = NodeBuilder::leaf(Node::Property(name.to_owned()))
                    .context_menu(move |ui| PropertyRow::show_context_menu(info, ui))
                    .label_ui(|ui| changed = ui.add(&mut *row).changed());

                if let Some(height) = height {
                    node = node.height(height);
                }

                builder.node(node);

                if changed {
                    let value = row.value.first();
                    let edits = session
                        .document
                        .selection()
                        .iter()
                        .map(|&id| Edit::SetProperty {
                            instance_id: id,
                            name_id: info.name,
                            value: value.clone(),
                        })
                        .collect();

                    session.document.push(Edit::Batch(edits));
                }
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
    pub fn show_context_menu(info: &PropertyInfo, ui: &mut Ui) {
        let owner = REFLECTION.class(info.owner);
        let name = REFLECTION.name(info.name);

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

impl Widget for &mut PropertyRow {
    fn ui(self, ui: &mut Ui) -> Response {
        let info = self.info;
        let mixed = self.value.mixed();
        let name = REFLECTION.name(info.name);
        let id = ui.make_persistent_id(self.info.name);

        SplitRow::new(info.name)
            .show(ui, |name_ui, value_ui| {
                if info.read_only {
                    name_ui.disable();
                    value_ui.disable();
                }

                name_ui.add(Label::new(name).truncate());

                value_ui.add(ValueEditor {
                    id,
                    value: &mut self.value.values[0],
                    info,
                    mixed,
                })
            })
            .inner
    }
}
