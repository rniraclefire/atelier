mod dock;

use std::path::Path;

use anyhow::Result;
use atelier_core::{Document, Place};
use atelier_ui::Theme;
use atelier_viewport::Graphics;
use egui::*;

use crate::dock::{Layout, Panels};

pub struct Editor {
    pub document: Document,
    pub panels: Panels,
    pub layout: Layout,
}

impl Editor {
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self {
            document: Document::new(Place::open(path)?),
            panels: Default::default(),
            layout: Default::default(),
        })
    }

    pub fn show(&mut self, ctx: &Context, graphics: &Graphics) {
        let theme = Theme::of_ctx(ctx);
        let frame = theme.frame();

        CentralPanel::default()
            .frame(
                frame
                    .inner_margin(Margin::ZERO)
                    .outer_margin(Margin::symmetric(0, theme.divider_width as i8)),
            )
            .show(&ctx, |ui| {
                self.layout
                    .show(ui, &mut self.document, &mut self.panels, graphics);
            });
    }
}
