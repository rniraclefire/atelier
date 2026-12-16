use atelier_ui::{ClassIcons, Theme};
use egui::*;
use r_engine::Reflection;

pub fn class_chain<'r>(reflection: &'r Reflection, class: &'r str) -> Vec<&'r str> {
    let mut chain = vec![class];
    let mut current = reflection.class_by_name(class);
    while let Some(superclass) = current.and_then(|info| info.superclass) {
        let info = reflection.class(superclass);
        chain.push(&info.name);
        current = Some(info);
    }
    chain
}

pub fn class_image(ui: &Ui, reflection: &Reflection, class: &str) -> Option<Image<'static>> {
    let size = Vec2::splat(Theme::of(ui).icon_size);
    ClassIcons::of(ui)
        .get(ui, class_chain(reflection, class))
        .map(|icon| Image::new(icon).fit_to_exact_size(size))
}

pub fn class_icon(ui: &mut Ui, reflection: &Reflection, class: &str) {
    if let Some(image) = class_image(ui, reflection, class) {
        ui.add(image);
    }
}
