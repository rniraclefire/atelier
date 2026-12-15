use atelier_core::{Document, Edit};
use atelier_ui::Theme;
use egui::*;
use r_engine::{InstanceId, Value};

use crate::Node;

pub enum Action {
    ResetProperties,

    RenameAttributes,
    RetypeAttributes,
    RemoveAttributes,

    Cut,
    Copy,
    Paste,

    OpenDocumentation,
}

impl Action {
    pub fn apply(
        self,
        ctx: &Context,
        document: &mut Document,
        selected: &[Node],
        instance_id: InstanceId,
    ) {
        let edits: Vec<Edit> = match self {
            Action::OpenDocumentation => {
                return ctx.open_url(OpenUrl::new_tab(Self::docs_url(
                    document,
                    instance_id,
                    selected,
                )));
            }

            Action::ResetProperties => {
                let place = document.place();
                let reflection = place.reflection();
                let class = place.class_of(instance_id);

                selected
                    .iter()
                    .filter_map(|node| {
                        let Node::Property(name_id) = node else {
                            return None;
                        };
                        let value = reflection.default_value(class, *name_id)?;
                        Some(Edit::SetProperty {
                            instance_id,
                            name_id: *name_id,
                            value,
                        })
                    })
                    .collect()
            }

            Action::RemoveAttributes => selected
                .iter()
                .filter_map(|node| {
                    let Node::Attribute(name) = node else {
                        return None;
                    };
                    Some(Edit::SetAttribute {
                        id: instance_id,
                        name: name.clone(),
                        value: Value::Nil,
                    })
                })
                .collect(),

            _ => return, // TODO
        };

        if !edits.is_empty() {
            document.push(Edit::Batch(edits));
        }
    }

    fn docs_url(document: &Document, instance_id: InstanceId, selected: &[Node]) -> String {
        const BASE: &str = "https://create.roblox.com/docs/reference/engine/classes";

        let place = document.place();
        let reflection = place.reflection();

        if let [Node::Property(property_id)] = selected {
            let property = reflection.property(*property_id);
            let class = &reflection.class(property.owner).name;
            let name = reflection.name(property.name);
            return format!("{BASE}/{class}#{name}");
        }

        format!("{BASE}/{}", place.class(instance_id).name)
    }
}
