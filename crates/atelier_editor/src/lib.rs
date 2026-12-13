mod dock;

use std::path::Path;

use anyhow::Result;
use atelier_core::{Document, Place};
use egui::*;

use crate::dock::{Layout, Panels};

pub struct Editor {
    document: Document,
    panels: Panels,
    layout: Layout,
}

impl Editor {
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self {
            document: Document::new(Place::open(path)?),
            panels: Default::default(),
            layout: Default::default(),
        })
    }

    pub fn show(&mut self, ctx: &Context) {
        CentralPanel::default().show(&ctx, |ui| {
            self.layout.show(ui, &mut self.document, &mut self.panels);
        });
    }
}
