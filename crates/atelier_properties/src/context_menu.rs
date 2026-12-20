use atelier_document::Document;
use atelier_ui::Theme;
use egui::*;
use r_engine::InstanceId;

use crate::{Node, actions::Action};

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

        self.act(ui, "Open Documentation", Action::OpenDocumentation, None);

        if self.action.is_some() {
            self.selected = selected.to_vec();
        }
    }

    pub fn apply(self, ctx: &Context, document: &mut Document, instance_id: InstanceId) {
        if let Some(action) = self.action {
            action.apply(ctx, document, &self.selected, instance_id);
        };
    }
}
