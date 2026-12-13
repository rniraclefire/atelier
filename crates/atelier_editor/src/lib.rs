mod dock;

use std::path::Path;

use atelier_core::{Document, Place};
use egui::*;

use crate::dock::{Layout, Panels};

pub struct Editor {
    document: Document,
    panels: Panels,
    layout: Layout,
}

impl Editor {
    pub fn open(path: &Path) -> Self {
        Self {
            document: Document::new(Place::open(path).expect("failed to open place")),
            panels: Panels,
            layout: Default::default(),
        }
    }

    pub fn show(&mut self, ctx: &Context) {
        CentralPanel::default().show(&ctx, |ui| {
            self.layout.show(ui, &self.document, &mut self.panels);
        });
    }
}
