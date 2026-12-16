use std::cell::RefCell;

use atelier_core::{Edit, Place};
use atelier_ui::{Button, ButtonStyle};
use egui::*;
use egui_ltreeview::{Action, NodeBuilder, TreeView, TreeViewBuilder, TreeViewState};
use r_engine::InstanceId;

use crate::{icons::class_icon, insert::Insert};

pub struct Tree<'a> {
    place: &'a Place,
    edits: RefCell<Vec<Edit>>,
}

impl<'a> Tree<'a> {
    const HOOK_INSET: f32 = 2.0;

    pub fn new(place: &'a Place) -> Self {
        Self {
            place,
            edits: RefCell::default(),
        }
    }

    pub fn into_edits(self) -> Vec<Edit> {
        self.edits.into_inner()
    }

    pub fn show(&self, ui: &mut Ui, state: &mut TreeViewState<InstanceId>) {
        let (_, actions) =
            TreeView::new(ui.make_persistent_id("explorer")).show_state(ui, state, |builder| {
                for &id in self.place.dom().children_of(self.place.world().game) {
                    self.build_node(builder, id);
                }
            });

        for action in actions {
            if let Action::SetSelected(ids) = action {
                self.push(Edit::Select(ids));
            }
        }
    }

    fn push(&self, edit: Edit) {
        self.edits.borrow_mut().push(edit);
    }

    fn children(&self, id: InstanceId) -> Vec<InstanceId> {
        self.place.dom().children_of(id).iter().copied().collect()
    }

    fn build_node(&self, builder: &mut TreeViewBuilder<'_, InstanceId>, id: InstanceId) {
        let children = self.children(id);
        let node = NodeBuilder::dir(id)
            .default_open(false)
            .label_ui(|ui| self.show_label(ui, id));

        if children.is_empty() {
            builder.node(node.closer(|ui, _| self.paint_hook(ui, id)));
        } else if builder.node(node) {
            for child in children {
                self.build_node(builder, child);
            }
        }

        builder.close_dir();
    }

    fn show_label(&self, ui: &mut Ui, id: InstanceId) {
        class_icon(ui, self.place.reflection(), &self.place.class(id).name);
        ui.label(self.place.name(id));

        let popup_id = Id::new(("explorer_insert", id));
        let hovered = ui.rect_contains_pointer(ui.max_rect());
        if !hovered && !Popup::is_id_open(ui.ctx(), popup_id) {
            return;
        }

        let button = Button::default().text("+").style(ButtonStyle::Ghost);
        Popup::menu(&ui.add(button)).id(popup_id).show(|ui| {
            if let Some(class) = Insert::show(ui) {
                self.push(Edit::Insert {
                    parents: vec![id],
                    class,
                });
            }
        });
    }

    fn paint_hook(&self, ui: &mut Ui, id: InstanceId) {
        let Some(parent) = self.place.dom().parent_of(id) else {
            return;
        };
        if parent == self.place.world().game {
            return;
        }

        let rect = ui.max_rect();
        let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
        let x = Rangef::new(rect.left() - Self::HOOK_INSET, rect.right());
        ui.painter().hline(x, rect.center().y, stroke);
    }
}
