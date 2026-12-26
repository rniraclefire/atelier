mod filter;
mod icons;
mod insert;
mod tree;

use atelier_session::Session;
use atelier_ui::{Toolbar, UiExt};
use egui::*;
use egui_ltreeview::TreeViewState;
use r_engine::InstanceId;

use crate::{filter::Filter, insert::Insert, tree::Tree};

#[derive(Default)]
pub struct Explorer {
    tree_state: TreeViewState<InstanceId>,
    filtered_state: TreeViewState<InstanceId>,
    insert: Insert,
    search: String,
}

impl Explorer {
    pub fn show(&mut self, ui: &mut Ui, Session { document, .. }: &mut Session) {
        ui.use_compact_spacing();
        let searched = Toolbar::top()
            .show(ui, |ui| ui.add_full_text_field(&mut self.search, "Search instances").changed())
            .inner;

        if searched {
            self.filtered_state = TreeViewState::default();
        }

        let filter = Filter::new(document.place(), &self.search);
        let state = match filter {
            Some(_) => &mut self.filtered_state,
            None => &mut self.tree_state,
        };

        let tree = Tree::new(document, filter.as_ref(), &mut self.insert);
        ScrollArea::both().auto_shrink(false).show(ui, |ui| tree.show(ui, state));

        for edit in tree.into_edits() {
            document.push(edit);
        }
    }
}
