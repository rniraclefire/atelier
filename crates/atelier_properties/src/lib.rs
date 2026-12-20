mod actions;
mod context_menu;
mod node;
mod tree;
mod value;

use atelier_session::Session;
use atelier_ui::{Search, TextField, Theme, Toolbar};
use egui::*;
use egui_ltreeview::{TreeView, TreeViewState};

pub use crate::node::Node;
use crate::{context_menu::ContextMenu, tree::Tree};

#[derive(Default)]
pub struct Properties {
    tree_state: TreeViewState<Node>,
    filtered_state: TreeViewState<Node>,
    search: String,
}

impl Properties {
    pub fn show(&mut self, ui: &mut Ui, Session { document, .. }: &mut Session) {
        let &[id] = document.selection().ids().iter().as_slice() else {
            ui.centered_and_justified(|ui| {
                ui.weak(if document.selection().is_empty() {
                    "Nothing selected"
                } else {
                    "Multiple selected"
                })
            });
            return;
        };

        ui.spacing_mut().item_spacing.y = 0.0;
        let searched = Toolbar::show(ui, |ui| {
            ui.add(
                TextField::new(&mut self.search)
                    .hint("Search properties")
                    .min_width(ui.available_width()),
            )
            .changed()
        })
        .inner;

        if searched {
            self.filtered_state = TreeViewState::default();
        }

        let tree = Tree::new(
            ui.ctx().clone(),
            document.place(),
            id,
            Search::new(&self.search),
        );

        let (tree_id, state) = if tree.is_filtered() {
            ("properties_filtered", &mut self.filtered_state)
        } else {
            ("properties", &mut self.tree_state)
        };

        let mut context_menu = ContextMenu::default();
        ScrollArea::vertical().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = Theme::of(ui).spacing;
            TreeView::new(ui.make_persistent_id(tree_id))
                .allow_drag_and_drop(false)
                .fallback_context_menu(|ui, selected| context_menu.show(ui, selected))
                .show_state(ui, state, |builder| tree.build(builder));
        });

        for edit in tree.into_edits() {
            document.push(edit);
        }

        context_menu.apply(ui.ctx(), document, id);
    }
}
