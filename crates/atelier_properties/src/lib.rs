use atelier_core::Document;
use egui::*;

#[derive(Default)]
pub struct Properties;

impl Properties {
    pub fn show(&mut self, ui: &mut Ui, document: &mut Document) {
        for selected in document.selection().ids() {
            ui.label(document.place().name(*selected));
        }
    }
}
