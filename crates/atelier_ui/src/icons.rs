use std::sync::Arc;

use egui::{Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2};
use iconflow::{Pack, Size, Style};

pub type Icon = fn(&Painter, Pos2, f32, Color32);

pub fn insert_fonts(definitions: &mut FontDefinitions) {
    for font in iconflow::fonts() {
        definitions.font_data.insert(
            font.family.into(),
            Arc::new(FontData::from_static(font.bytes)),
        );
        definitions.families.insert(
            FontFamily::Name(font.family.into()),
            vec![font.family.into()],
        );
    }
}

fn draw(painter: &Painter, center: Pos2, size: f32, color: Color32, name: &str) {
    let Ok(icon) = iconflow::try_icon(Pack::Phosphor, name, Style::Regular, Size::Regular) else {
        log::warn!("missing tabler icon {name:?}");
        return;
    };

    let Some(glyph) = char::from_u32(icon.codepoint) else {
        return;
    };

    painter.text(
        center,
        Align2::CENTER_CENTER,
        glyph,
        FontId::new(size, FontFamily::Name(icon.family.into())),
        color,
    );
}

macro_rules! tabler_icons {
    ($($function:ident => $name:literal),* $(,)?) => {
        $(
            pub fn $function(painter: &Painter, center: Pos2, size: f32, color: Color32) {
                draw(painter, center, size, color, $name);
            }
        )*
    };
}

tabler_icons! {
    plus => "plus",
    folder => "folder",
    binoculars => "binoculars",
    github => "github-logo",
}
