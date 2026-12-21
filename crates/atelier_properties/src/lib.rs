mod attributes;
mod model;
mod properties;
mod tags;
mod value_editor;

use atelier_document::Edit;
use atelier_session::Session;
use egui::*;
use egui_ltreeview::{TreeView, TreeViewState};
use r_engine::Str;

use crate::{
    attributes::{AttributeCreator, AttributeView},
    properties::PropertyView,
    tags::{TagCreator, TagView},
};

#[derive(Hash, PartialEq, Eq, Clone, Debug)]
pub enum Node {
    Category(String),
    Property(String),

    Attributes,
    Attribute(String),

    Tags,
    Tag(String),
}

#[derive(Default)]
pub struct Properties {
    tree_state: TreeViewState<Node>,
    attribute_creator: AttributeCreator,
    tag_creator: TagCreator,
}

impl Properties {
    pub fn show(&mut self, ui: &mut Ui, session: &mut Session) {
        let selection = &session.document.selection().to_vec();
        let property_view = PropertyView::new(session, selection);
        let attribute_view = AttributeView::new(session, selection);
        let tag_view = TagView::new(session, selection);

        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            self.tree_state.set_selected(vec![]);
            let ctx = ui.ctx().clone();
            TreeView::new(ui.make_persistent_id("properties"))
                .allow_drag_and_drop(false)
                .allow_multi_selection(false)
                .show_state(ui, &mut self.tree_state, |builder| {
                    property_view.build(builder, session, &ctx);
                    attribute_view.build(builder, session, &mut self.attribute_creator);
                    tag_view.build(builder, session, &mut self.tag_creator);
                });
        });

        if std::mem::take(&mut self.attribute_creator.submitted) {
            let name = std::mem::take(&mut self.attribute_creator.name);
            let value = std::mem::take(&mut self.attribute_creator.kind).value();
            session.document.push(Edit::Batch(
                selection
                    .iter()
                    .map(|id| Edit::SetAttribute {
                        id: *id,
                        name: Str::new(name.as_bytes()),
                        value: value.clone(),
                    })
                    .collect(),
            ));
        }

        if std::mem::take(&mut self.tag_creator.submitted) {
            let tag = std::mem::take(&mut self.tag_creator.name);
            session.document.push(Edit::Batch(
                selection
                    .iter()
                    .map(|id| Edit::AddTag { id: *id, tag: Str::new(tag.as_bytes()) })
                    .collect(),
            ));
        }
    }
}
