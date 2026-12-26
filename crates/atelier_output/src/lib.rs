use atelier_session::Session;
use atelier_theme::Face;
use atelier_ui::{Toolbar, UiExt};
use egui::*;

#[derive(Default)]
pub struct Output {
    search: String,
    // code: String,
}

impl Output {
    pub fn show(&mut self, ui: &mut Ui, session: &mut Session) {
        let theme = ui.theme();
        let font = theme.typography.font(Face::Mono);
        let row_height = ui.fonts_mut(|fonts| fonts.row_height(&font));

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            // SOON
            // Toolbar::bottom().show(ui, |ui| {
            //     ui.add_text_field(&mut self.code, "Run Luau");
            // });

            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                Toolbar::top().show(ui, |ui| {
                    ui.add_text_field(&mut self.search, "Search output");
                });

                let state = session.document.state();
                let entries = &state.output.entries;
                let search = self.search.to_lowercase();
                let visible: Vec<usize> = (0..entries.len())
                    .filter(|&index| {
                        search.is_empty() || entries[index].message.to_lowercase().contains(&search)
                    })
                    .collect();

                ScrollArea::vertical().auto_shrink(false).show_rows(
                    ui,
                    row_height,
                    visible.len(),
                    |ui, rows| {
                        for row in rows {
                            let entry = &entries[visible[row]];

                            let color = match entry.kind {
                                "MessageError" => theme.palette.danger(),
                                "MessageWarning" => theme.palette.warning(),
                                _ => theme.palette.foreground,
                            };

                            ui.add(
                                Label::new(
                                    RichText::new(&entry.message).font(font.clone()).color(color),
                                )
                                .truncate(),
                            );
                        }
                    },
                );
            });
        });
    }
}
