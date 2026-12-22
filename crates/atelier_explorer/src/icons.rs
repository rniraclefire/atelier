use atelier_document::REFLECTION;
use atelier_ui::{ClassIcons, UiExt};
use egui::*;

pub fn superclasses(class: &str) -> impl Iterator<Item = &'static str> {
    std::iter::successors(REFLECTION.class_by_name(class), |info| {
        info.superclass.map(|id| REFLECTION.class(id))
    })
    .skip(1)
    .map(|info| &*info.name)
}

pub fn class_image(ui: &Ui, class: &str) -> Option<Image<'static>> {
    let size = Vec2::splat(ui.theme().metrics.icon_size);
    ClassIcons::of(ui)
        .get(ui, class, superclasses(class))
        .map(|icon| Image::new(icon).fit_to_exact_size(size))
}

pub fn class_icon(ui: &mut Ui, class: &str) {
    if let Some(image) = class_image(ui, class) {
        ui.add(image);
    }
}
