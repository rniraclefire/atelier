use std::collections::BTreeMap;

use atelier_session::Session;
use atelier_ui::SplitRow;
use egui::*;
use egui_ltreeview::{NodeBuilder, TreeViewBuilder};
use r_engine::{InstanceId, Value};

use crate::{
    Node,
    model::{Merge, Shared},
};

pub struct AttributeView(pub BTreeMap<String, Shared<Value>>);

impl AttributeView {
    pub fn new(session: &Session, selection: &[InstanceId]) -> Self {
        let mut merge = Merge::default();
        let place = session.document.place();
        for &id in selection {
            for (name, value) in place.attributes(id) {
                merge.add(name.to_string(), value);
            }
        }
        Self(merge.finish(selection.len()))
    }

    pub fn build(self, builder: &mut TreeViewBuilder<Node>, creator: &mut AttributeCreator) {
        builder.node(Self::build_header(creator));

        for (name, shared) in self.0 {
            builder.node(Self::build_row(name, shared));
        }

        builder.close_dir();
    }

    fn build_header(creator: &mut AttributeCreator) -> NodeBuilder<'_, Node> {
        NodeBuilder::dir(Node::Attributes).label_ui(|ui| {
            ui.label("Attributes");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                creator.show(ui);
            });
        })
    }

    fn build_row(name: String, _shared: Shared<Value>) -> NodeBuilder<'static, Node> {
        NodeBuilder::leaf(Node::Attribute(name.clone())).label_ui(move |ui| {
            SplitRow::new(name.as_str()).show(ui, |name_ui, _shared_ui| {
                name_ui.add(Label::new(&name).truncate());
            });
        })
    }
}

#[derive(Default)]
pub struct AttributeCreator {
    pub name: String,
    pub submitted: bool,
}

impl AttributeCreator {
    pub fn show(&mut self, ui: &mut Ui) {
        Popup::from_toggle_button_response(&ui.button("New"))
            .align(RectAlign::TOP)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.weak("Name");
                ui.text_edit_singleline(&mut self.name);

                ui.weak("Type");

                if ui.button("Create").clicked() {
                    self.submitted = true;
                    ui.close();
                };
            });
    }
}
