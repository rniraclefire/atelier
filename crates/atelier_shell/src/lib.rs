mod dock;

use std::path::Path;

use anyhow::Result;
use atelier_document::{Document, Place};
use atelier_ui::Theme;
use atelier_viewport::Graphics;
use egui::*;

use crate::dock::{Layout, Panels};

const SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
const UNDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
const REDO: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z);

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

        TopBottomPanel::top("editor_top_bar")
            .frame(frame)
            .show_separator_line(true)
            .show(ctx, |ui| {
                MenuBar::new().ui(ui, |ui| {
                    ui.menu_button("File", |ui| {
                        Theme::style_menu(ui);
                        let save =
                            Button::new("Save").shortcut_text(ui.ctx().format_shortcut(&SAVE));
                        if ui.add(save).clicked() {}
                    });

                    ui.menu_button("Edit", |ui| {
                        Theme::style_menu(ui);
                        let undo =
                            Button::new("Undo").shortcut_text(ui.ctx().format_shortcut(&UNDO));
                        if ui.add(undo).clicked() {}
                    });
                });
            });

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
                self.layout
                    .show(ui, &mut self.document, &mut self.panels, graphics);
            });
    }
}
