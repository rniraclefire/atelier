mod icons;
mod insert;
mod tree;

use atelier_core::Document;
use atelier_ui::Theme;
use egui::*;
use egui_ltreeview::TreeViewState;
use r_engine::InstanceId;

use crate::tree::Tree;

#[derive(Default)]
pub struct Explorer {
    tree_state: TreeViewState<InstanceId>,
}

impl Explorer {
    pub fn show(&mut self, ui: &mut Ui, document: &mut Document) {
        let theme = Theme::of(ui);
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.spacing_mut().interact_size.y = theme.row_height;

        let tree = Tree::new(document.place());
        ScrollArea::both()
            .auto_shrink(false)
            .show(ui, |ui| tree.show(ui, &mut self.tree_state));

        for edit in tree.into_edits() {
            document.push(edit);
        }
    }
}
