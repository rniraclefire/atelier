use std::cell::Ref;

use atelier_core::{Document, Edit, Place};
use egui::*;
use egui_ltreeview::{Action, NodeBuilder, TreeView, TreeViewBuilder};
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

        let node = NodeBuilder::dir(id).default_open(false).label(name);

        if children.is_empty() {
            builder.node(node);
            builder.close_dir();
            return;
        }

        if builder.node(node) {
            for child in children {
                Self::build_node(builder, place, child);
            }
        }

        builder.close_dir();
    }

    pub fn show(&mut self, ui: &mut Ui, document: &mut Document) {
        ScrollArea::vertical().show(ui, |ui| {
            let (_, actions) =
                TreeView::new(ui.make_persistent_id("explorer")).show(ui, |builder| {
                    let place = document.place();
                    for id in place.dom().children_of(place.world().game) {
                        Self::build_node(builder, place, *id);
                    }
                });

            for action in actions {
                match action {
                    Action::SetSelected(ids) => document.push(Edit::Select(ids)),
                    _ => {}
                }
            }
        });
    }
}
