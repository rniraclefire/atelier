use std::collections::BTreeSet;

use atelier_document::Edit;
use atelier_session::Session;
use atelier_ui::{AnchoredPopup, Button, ButtonStyle, UiExt};
use egui::*;
use egui_ltreeview::{NodeBuilder, TreeViewBuilder};
use r_engine::{InstanceId, Str};

use crate::{Node, model::Merge};

pub struct TagView(pub BTreeSet<String>);

impl TagView {
    pub fn new(session: &Session, selection: &[InstanceId]) -> Self {
        let mut merge = Merge::default();
        let place = session.document.place();
        for &id in selection {
            for tag in place.tags(id) {
                merge.add(tag.to_string(), ());
            }
        }
        Self(merge.finish(selection.len()).into_keys().collect())
    }

    pub fn build(
        self,
        builder: &mut TreeViewBuilder<Node>,
        session: &mut Session,
        creator: &mut TagCreator,
    ) {
        builder.node(Self::build_header(creator));

        for tag in &self.0 {
            let mut removed = false;
            builder.node(Self::build_row(tag, &mut removed));

            if removed {
                let edits = session
                    .document
                    .selection()
                    .iter()
                    .map(|&id| Edit::RemoveTag { id, tag: Str::new(tag.as_bytes()) });
                session.document.push(Edit::Batch(edits.collect()));
            }
        }

        builder.close_dir();
    }

    fn build_header(creator: &mut TagCreator) -> NodeBuilder<'_, Node> {
        NodeBuilder::dir(Node::Tags).label_ui(|ui| {
            ui.label("Tags");
            ui.right_aligned(|ui| {
                ui.add_gap();
                creator.show(ui);
            });
        })
    }

    fn build_row<'a>(tag: &'a str, removed: &'a mut bool) -> NodeBuilder<'a, Node> {
        NodeBuilder::leaf(Node::Tag(tag.to_owned())).label_ui(move |ui| {
            ui.add(Label::new(tag).truncate());
            ui.right_aligned(|ui| {
                ui.add_gap();
                *removed = ui.add(Button::default().style(ButtonStyle::Ghost).text("×")).clicked();
            });
        })
    }
}

#[derive(Default)]
pub struct TagCreator {
    pub name: String,
    pub submitted: bool,
}

impl TagCreator {
    pub fn show(&mut self, ui: &mut Ui) {
        AnchoredPopup::new(Id::new("tag_creator")).show(&ui.button("New"), |ui| {
            ui.use_popup_width();

            let response = ui.add_text_field(&mut self.name, "Tag");
            let entered = response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));

            ui.right_aligned(|ui| {
                let valid = !self.name.is_empty();
                if valid && (entered || ui.add(Button::default().text("Add")).clicked()) {
                    self.submitted = true;
                    ui.close();
                }

                if ui.add(Button::default().text("Cancel")).clicked() {
                    ui.close();
                }
            });
        });
    }
}
