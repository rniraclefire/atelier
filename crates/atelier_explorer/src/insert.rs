use std::sync::LazyLock;

use atelier_ui::Theme;
use egui::*;
use r_engine::{ClassId, reflection::Reflection};

use crate::icons::class_image;

static CLASSES: LazyLock<Vec<ClassId>> = LazyLock::new(|| {
    Reflection::shared()
        .map(|reflection| {
            reflection
                .all_classes()
                .filter(|class| class.creatable)
                .map(|class| class.id)
                .collect()
        })
        .unwrap_or_default()
});

pub struct Insert;

impl Insert {
    pub fn show(ui: &mut Ui) -> Option<ClassId> {
        let Ok(reflection) = Reflection::shared() else {
            return None;
        };

        let mut picked = None;

        let theme = Theme::of(ui);
        ScrollArea::vertical()
            .max_height(theme.row_height * f32::from(theme.combo_rows))
            .show(ui, |ui| {
                Theme::style_menu(ui);
                for id in CLASSES.iter() {
                    let name = &reflection.class(*id).name;
                    let image = class_image(ui, &reflection, name);

                    let button = Button::opt_image_and_text(image, Some(name.into()))
                        .min_size(vec2(0.0, theme.row_height));

                    if ui.add(button).clicked() {
                        picked = Some(*id);
                    }
                }
            });

        picked
    }
}
