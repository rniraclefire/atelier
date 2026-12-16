use atelier_ui::{ClassIcons, Theme};
use egui::*;
use r_engine::Reflection;

pub fn superclasses<'r>(
    reflection: &'r Reflection,
    class: &str,
) -> impl Iterator<Item = &'r str> + use<'r> {
    std::iter::successors(reflection.class_by_name(class), |info| {
        info.superclass.map(|id| reflection.class(id))
    })
    .skip(1)
    .map(|info| &*info.name)
}

pub fn class_image(ui: &Ui, reflection: &Reflection, class: &str) -> Option<Image<'static>> {
    let size = Vec2::splat(Theme::of(ui).icon_size);
    ClassIcons::of(ui)
        .get(ui, class, superclasses(reflection, class))
        .map(|icon| Image::new(icon).fit_to_exact_size(size))
}

pub fn class_icon(ui: &mut Ui, reflection: &Reflection, class: &str) {
    if let Some(image) = class_image(ui, reflection, class) {
        ui.add(image);
    }
}
