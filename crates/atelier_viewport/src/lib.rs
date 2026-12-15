mod graphics;
mod thread;

use atelier_core::Document;
use egui::*;

pub use graphics::Graphics;

#[derive(Default)]
pub struct Viewport {
    frame: u32,
}

impl Viewport {
    pub fn show(&mut self, ui: &mut Ui, document: &mut Document, graphics: &Graphics) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        if rect.width() < 1.0 || rect.height() < 1.0 {
            return;
        }

        document
            .recorder()
            .sample(&document.place().engine_rc(), self.frame);
        self.frame += 1;
    }
}
