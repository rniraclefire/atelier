use std::cell::Ref;

use atelier_core::{Document, Place};
use egui::*;
use egui_ltreeview::{NodeBuilder, TreeView, TreeViewBuilder};
use r_engine::{Dom, InstanceId};

#[derive(Default)]
pub struct Explorer {}

impl Explorer {
    fn children(place: &Place, id: InstanceId) -> Vec<InstanceId> {
        place.dom().children_of(id).iter().copied().collect()
    }

    fn build_node(builder: &mut TreeViewBuilder<'_, InstanceId>, place: &Place, id: InstanceId) {
        let name = place.name(id);
        let children = Self::children(place, id);

        if children.is_empty() {
            builder.node(NodeBuilder::leaf(id).label(name));
            return;
        }

        if builder.node(NodeBuilder::dir(id).label(name)) {
            for child in children {
                Self::build_node(builder, place, child);
            }
        }

        builder.close_dir();
    }

    pub fn show(&mut self, ui: &mut Ui, document: &mut Document) {
        ScrollArea::vertical().show(ui, |ui| {
            TreeView::new(ui.make_persistent_id("explorer")).show(ui, |builder| {
                let place = document.place();
                for id in place.dom().children_of(place.world().game) {
                    Self::build_node(builder, place, *id);
                }
            });
        });
    }
}
