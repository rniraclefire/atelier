mod dock;

use std::path::Path;

use anyhow::Result;
use atelier_document::{Document, Place};
use atelier_graphics::Graphics;
use atelier_session::Session;
use atelier_ui::Theme;
use egui::*;

use crate::dock::{Layout, Panels};

pub struct Editor {
    pub session: Session,
    pub panels: Panels,
    pub layout: Layout,
}

impl Editor {
    pub fn open(path: &Path, graphics: Graphics) -> Result<Self> {
        let document = Document::new(Place::open(path)?);
        let host = Session::new(document, graphics);

        Ok(Self {
            session: host,
            panels: Default::default(),
            layout: Default::default(),
        })
    }

    pub fn show(&mut self, ctx: &Context) {
        let theme = Theme::of_ctx(ctx);
        let frame = theme.frame();

        TopBottomPanel::bottom("editor_status_bar")
            .frame(frame)
            .show_separator_line(true)
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    ui.label(format!(
                        "FPS: {}",
                        ui.input(|input| 1.0 / input.stable_dt).round()
                    ));
                });
            });

        CentralPanel::default()
            .frame(frame.inner_margin(Margin::ZERO).outer_margin(Margin::ZERO))
            .show(&ctx, |ui| {
                self.layout.show(ui, &mut self.session, &mut self.panels);
            });

        self.session.flush();
    }
}
