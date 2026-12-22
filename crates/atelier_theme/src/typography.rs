use std::{collections::BTreeMap, iter, sync::Arc};

use egui::*;
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

#[derive(Clone, Copy, PartialEq, Eq, Debug, strum::EnumIter)]
pub enum Face {
    Regular,
    Medium,
    SemiBold,
    Bold,
    Italic,
    Mono,
    MonoBold,
    MonoItalic,
    MonoBoldItalic,
}

impl Face {
    pub fn family(self) -> FontFamily {
        match self {
            Self::Regular => FontFamily::Proportional,
            Self::Mono => FontFamily::Monospace,
            _ => FontFamily::Name(self.name().into()),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Regular => "Katagami Sans Regular",
            Self::Medium => "Katagami Sans Medium",
            Self::SemiBold => "Katagami Sans SemiBold",
            Self::Bold => "Katagami Sans Bold",
            Self::Italic => "Katagami Sans Italic",
            Self::Mono => "Katagami Mono Regular",
            Self::MonoBold => "Katagami Mono Bold",
            Self::MonoItalic => "Katagami Mono Italic",
            Self::MonoBoldItalic => "Katagami Mono Bold Italic",
        }
    }

    fn bytes(self) -> &'static [u8] {
        match self {
            Self::Regular => include_bytes!("../assets/KatagamiSans-Regular.ttf"),
            Self::Medium => include_bytes!("../assets/KatagamiSans-Medium.ttf"),
            Self::SemiBold => include_bytes!("../assets/KatagamiSans-SemiBold.ttf"),
            Self::Bold => include_bytes!("../assets/KatagamiSans-Bold.ttf"),
            Self::Italic => include_bytes!("../assets/KatagamiSans-Italic.ttf"),
            Self::Mono => include_bytes!("../assets/KatagamiMono-Regular.ttf"),
            Self::MonoBold => include_bytes!("../assets/KatagamiMono-Bold.ttf"),
            Self::MonoItalic => include_bytes!("../assets/KatagamiMono-Italic.ttf"),
            Self::MonoBoldItalic => include_bytes!("../assets/KatagamiMono-BoldItalic.ttf"),
        }
    }

    fn base(self) -> Self {
        match self {
            Self::Mono | Self::MonoBold | Self::MonoItalic | Self::MonoBoldItalic => Self::Mono,
            _ => Self::Regular,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Typography {
    pub small: f32,
    pub body: f32,
    pub heading: f32,
    pub monospace: f32,
}

impl Typography {
    pub const DEFAULT: Self = Self::sized(12.0);

    const SMALL_SCALE: f32 = 0.75;
    const HEADING_SCALE: f32 = 1.25;
    const STRONG: Face = Face::SemiBold;

    pub const fn sized(body: f32) -> Self {
        Self {
            small: body * Self::SMALL_SCALE,
            body,
            heading: body * Self::HEADING_SCALE,
            monospace: body,
        }
    }

    pub fn strong() -> FontFamily {
        Self::STRONG.family()
    }

    pub fn strong_font(&self) -> FontId {
        FontId::new(self.body, Self::strong())
    }

    pub fn font(&self, face: Face) -> FontId {
        let size = if face.base() == Face::Mono { self.monospace } else { self.body };
        FontId::new(size, face.family())
    }

    pub fn install_fonts(ctx: &Context) {
        let mut fonts = FontDefinitions::default();

        for face in Face::iter() {
            fonts
                .font_data
                .insert(face.name().to_owned(), Arc::new(FontData::from_static(face.bytes())));
        }

        for base in [Face::Regular, Face::Mono] {
            fonts.families.entry(base.family()).or_default().insert(0, base.name().to_owned());
        }

        for face in Face::iter().filter(|&face| face != face.base()) {
            let fallbacks = fonts.families.get(&face.base().family()).cloned().unwrap_or_default();
            let chain = iter::once(face.name().to_owned()).chain(fallbacks).collect();
            fonts.families.insert(face.family(), chain);
        }

        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);

        ctx.set_fonts(fonts);
    }

    pub fn apply(&self, text_styles: &mut BTreeMap<TextStyle, FontId>) {
        for (style, size, family) in [
            (TextStyle::Small, self.small, Face::Regular.family()),
            (TextStyle::Body, self.body, Face::Regular.family()),
            (TextStyle::Button, self.body, Face::Regular.family()),
            (TextStyle::Heading, self.heading, Self::strong()),
            (TextStyle::Monospace, self.monospace, Face::Mono.family()),
        ] {
            text_styles.insert(style, FontId::new(size, family));
        }
    }
}
