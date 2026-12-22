use std::{cmp::Reverse, sync::LazyLock};

use atelier_ui::{Search, Toolbar, UiExt};
use egui::*;
use r_engine::{ClassId, reflection::Reflection};

use crate::icons::class_image;

static CLASSES: LazyLock<Vec<ClassId>> = LazyLock::new(|| {
    Reflection::shared()
        .map(|reflection| {
            reflection.all_classes().filter(|class| class.creatable).map(|class| class.id).collect()
        })
        .unwrap_or_default()
});

#[derive(Default)]
pub struct Insert {
    search: String,
}

impl Insert {
    pub fn show(&mut self, ui: &mut Ui) -> Option<ClassId> {
        let Ok(reflection) = Reflection::shared() else {
            return None;
        };

        ui.spacing_mut().item_spacing.y = 0.0;
        Toolbar::show(ui, |ui| {
            ui.add_text_field(&mut self.search, "Search objects");
        });

        let classes = self.ranked(&reflection);
        let theme = ui.theme();
        let mut picked = None;

        ScrollArea::vertical()
            .max_height(theme.metrics.row_height * f32::from(theme.metrics.menu_rows))
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.use_compact_spacing();
                for id in classes {
                    let name = &reflection.class(id).name;
                    let image = class_image(ui, name);
                    let button = Button::opt_image_and_text(image, Some(name.into()))
                        .min_size(vec2(0.0, theme.metrics.row_height));

                    if ui.add(button).clicked() {
                        picked = Some(id);
                    }
                }
            });

        if picked.is_some() {
            self.search.clear();
        }

        picked
    }

    fn ranked(&self, reflection: &Reflection) -> Vec<ClassId> {
        let Some(mut search) = Search::new(&self.search) else {
            return CLASSES.clone();
        };

        let mut scored: Vec<(ClassId, u32)> = CLASSES
            .iter()
            .filter_map(|&id| search.score(&reflection.class(id).name).map(|score| (id, score)))
            .collect();
        scored.sort_by_key(|&(_, score)| Reverse(score));
        scored.into_iter().map(|(id, _)| id).collect()
    }
}
