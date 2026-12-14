use std::cell::Ref;

use atelier_core::{Document, Edit, Place};
use atelier_ui::Theme;
use egui::*;
use egui_ltreeview::{Action, NodeBuilder, TreeView, TreeViewBuilder, TreeViewState};
use r_engine::InstanceId;

#[derive(Default)]
pub struct Explorer {
    tree_state: TreeViewState<InstanceId>,
}

impl Explorer {
    const HOOK_INSET: f32 = 2.0;

    fn children(place: &Place, id: InstanceId) -> Vec<InstanceId> {
        place.dom().children_of(id).iter().copied().collect()
    }

    fn build_node(builder: &mut TreeViewBuilder<'_, InstanceId>, place: &Place, id: InstanceId) {
        let name = place.name(id);
        let children = Self::children(place, id);

        let node = NodeBuilder::dir(id).default_open(false).label(name);

        if children.is_empty() {
            builder.node(node.closer(|ui, _| {
                if let Some(parent) = place.dom().parent_of(id)
                    && parent != place.world().game
                {
                    let rect = ui.max_rect();
                    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
                    let x = egui::Rangef::new(rect.left() - Self::HOOK_INSET, rect.right());
                    ui.painter().hline(x, rect.center().y, stroke);
                }
            }));
        } else if builder.node(node) {
            for child in children {
                Self::build_node(builder, place, child);
            }
        }

        builder.close_dir();
    }

    pub fn show_tree(
        &mut self,
        ui: &mut Ui,
        document: &mut Document,
    ) -> (Response, Vec<Action<InstanceId>>) {
        TreeView::new(ui.make_persistent_id("explorer")).show_state(
            ui,
            &mut self.tree_state,
            |builder| {
                let place = document.place();
                for id in place.dom().children_of(place.world().game) {
                    Self::build_node(builder, place, *id);
                }
            },
        )
    }

    pub fn show(&mut self, ui: &mut Ui, document: &mut Document) {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.spacing_mut().interact_size.y = Theme::of(ui).row_height;

        let (_, actions) = ScrollArea::both()
            .auto_shrink(false)
            .show(ui, |ui| self.show_tree(ui, document))
            .inner;

        for action in actions {
            match action {
                Action::SetSelected(ids) => document.push(Edit::Select(ids)),
                _ => {}
            }
        }
    }
}
