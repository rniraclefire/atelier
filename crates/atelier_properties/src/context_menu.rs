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

    CopyName,
    CopyCode,

    OpenDocumentation,
}

#[derive(Default)]
pub struct ContextMenu {
    action: Option<Action>,
    selected: Vec<Node>,
}

impl ContextMenu {
    fn act(
        &mut self,
        ui: &mut Ui,
        label: impl Into<WidgetText>,
        action: Action,
        shortcut: Option<KeyboardShortcut>,
    ) {
        let mut button = Button::new(label);
        if let Some(shortcut) = shortcut {
            button = button.shortcut_text(ui.ctx().format_shortcut(&shortcut));
        }

        if ui.add(button).clicked() {
            self.action = Some(action);
        }
    }

    pub fn show(&mut self, ui: &mut Ui, selected: &[Node]) {
        Theme::style_menu(ui);

        let has_properties = selected.iter().any(|n| matches!(n, Node::Property(_)));
        ui.add_enabled_ui(has_properties, |ui| {
            self.act(ui, "Reset Properties", Action::ResetProperties, None);
        });

        ui.separator();

        let has_attributes = selected.iter().any(|n| matches!(n, Node::Attribute(_)));
        ui.add_enabled_ui(has_attributes, |ui| {
            self.act(ui, "Rename Attributes", Action::RenameAttributes, None);
            self.act(ui, "Retype Attributes", Action::RetypeAttributes, None);
            self.act(ui, "Delete Attributes", Action::RemoveAttributes, None);
        });

        ui.separator();

        self.act(
            ui,
            "Cut",
            Action::Cut,
            Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::X)),
        );

        self.act(
            ui,
            "Copy",
            Action::Copy,
            Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::C)),
        );

        self.act(
            ui,
            "Paste",
            Action::Paste,
            Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::V)),
        );

        ui.separator();

        self.act(ui, "Copy Name", Action::CopyCode, None);
        self.act(ui, "Copy Code", Action::CopyCode, None);

        ui.separator();

        self.act(ui, "Open Documentation", Action::OpenDocumentation, None);

        if self.action.is_some() {
            self.selected = selected.to_vec();
        }
    }

    pub fn apply(self, ctx: &Context, document: &mut Document, instance_id: InstanceId) {
        let Some(action) = self.action else {
            return;
        };
        let selected = &self.selected;

        let edits: Vec<Edit> = match action {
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
