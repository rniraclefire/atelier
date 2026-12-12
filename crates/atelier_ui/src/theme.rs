use std::borrow::Cow;

use gpui_kit::{component::Theme, *};

pub fn load_fonts(cx: &mut App) {
    cx.text_system()
        .add_fonts(vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/KatagamiMono[wght].ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../assets/fonts/KatagamiText[wght].ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../assets/fonts/KatagamiSerif[wght].ttf").as_slice()),
            Cow::Borrowed(include_bytes!("../assets/fonts/KatagamiSans[wght].ttf").as_slice()),
        ])
        .expect("failed to load fonts");
}

pub fn load_theme(cx: &mut App) {
    load_fonts(cx);

    let theme = Theme::global_mut(cx);
    theme.font_family = SharedString::from("Katagami Sans");
    theme.mono_font_family = SharedString::from("Katagami Mono");
}
