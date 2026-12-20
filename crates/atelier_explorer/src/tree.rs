use std::cell::RefCell;

use atelier_document::{Document, Edit, Place};
use atelier_ui::{Button, ButtonStyle, Theme};
use egui::*;
use egui_ltreeview::{Action, NodeBuilder, TreeView, TreeViewBuilder, TreeViewState};
use r_engine::InstanceId;

use crate::{filter::Filter, icons::class_icon, insert::Insert};

pub struct Tree<'a> {
    document: &'a Document,
    filter: Option<&'a Filter>,
    insert: RefCell<&'a mut Insert>,
    edits: RefCell<Vec<Edit>>,
}

impl<'a> Tree<'a> {
    const HOOK_INSET: f32 = 2.0;

    pub fn new(document: &'a Document, filter: Option<&'a Filter>, insert: &'a mut Insert) -> Self {
        Self {
            document,
            filter,
            insert: RefCell::new(insert),
            edits: RefCell::default(),
        }
    }

    pub fn into_edits(self) -> Vec<Edit> {
        self.edits.into_inner()
    }

    fn place(&self) -> &'a Place {
        self.document.place()
    }

    pub fn show(&self, ui: &mut Ui, state: &mut TreeViewState<InstanceId>) {
        ui.spacing_mut().interact_size.y = Theme::of(ui).row_height;

        let id = match self.filter {
            Some(_) => ui.make_persistent_id("explorer_filtered"),
            None => ui.make_persistent_id("explorer"),
        };

        // Must run before `show_state`, which holds `state` for the whole closure.
        self.sync_selection(state);

        let (_, actions) = TreeView::new(id).show_state(ui, state, |builder| {
            let place = self.place();
            for &id in place.dom().children_of(place.world().game) {
                self.build_node(builder, id);
            }
        });

        for action in actions {
            if let Action::SetSelected(ids) = action {
                self.push(Edit::Select(ids));
            }
        }
    }

    /// If something outside the tree changed the selection (insert, undo,
    /// viewport), show it here and expand its parents. When the tree made
    /// the change itself the two already match, so this does nothing.
    fn sync_selection(&self, state: &mut TreeViewState<InstanceId>) {
        let selected = self.document.selection().ids();
        if state.selected().as_slice() == selected {
            return;
        }

        state.set_selected(selected.to_vec());

        // egui_ltreeview 0.6.1's expand_parents_of is an unimplemented stub,
        // so walk the parents ourselves.
        let place = self.place();
        for &id in selected {
            let mut parent = place.parent(id);
            while let Some(p) = parent {
                state.set_openness(p, true);
                parent = place.parent(p);
            }
        }
    }

    fn push(&self, edit: Edit) {
        self.edits.borrow_mut().push(edit);
    }

    fn is_visible(&self, id: InstanceId) -> bool {
        self.filter.is_none_or(|filter| filter.contains(id))
    }

    fn children(&self, id: InstanceId) -> Vec<InstanceId> {
        self.place()
            .dom()
            .children_of(id)
            .iter()
            .copied()
            .filter(|&child| self.is_visible(child))
            .collect()
    }

    fn build_node(&self, builder: &mut TreeViewBuilder<'_, InstanceId>, id: InstanceId) {
        if !self.is_visible(id) {
            return;
        }

        let children = self.children(id);
        let node = NodeBuilder::dir(id)
            .default_open(self.filter.is_some())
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
        let place = self.place();
        class_icon(ui, place.reflection(), &place.class(id).name);
        ui.label(place.name(id));

        let popup_id = Id::new(("explorer_insert", id));
        let hovered = ui.rect_contains_pointer(ui.max_rect());
        if !hovered && !Popup::is_id_open(ui.ctx(), popup_id) {
            return;
        }

        let theme = Theme::of(ui);

        let button = Button::default().text("+").style(ButtonStyle::Ghost);
        Popup::menu(&ui.add(button))
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .frame(theme.window_frame().inner_margin(Margin::ZERO))
            .width(theme.popup_width)
            .id(popup_id)
            .show(|ui| {
                if let Some(class) = self.insert.borrow_mut().show(ui) {
                    ui.close();
                    self.push(Edit::Insert {
                        parents: vec![id],
                        class,
                    });
                }
            });
    }

    fn paint_hook(&self, ui: &mut Ui, id: InstanceId) {
        let place = self.place();
        let Some(parent) = place.dom().parent_of(id) else {
            return;
        };
        if parent == place.world().game {
            return;
        }

        let rect = ui.max_rect();
        let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
        let x = Rangef::new(rect.left() - Self::HOOK_INSET, rect.right());
        ui.painter().hline(x, rect.center().y, stroke);
    }
}
