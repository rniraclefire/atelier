use atelier_home::Home;
use gpui_kit::*;

pub enum Screen {
    Home(Entity<Home>),
}

pub struct Atelier {
    screen: Screen,
}

impl Atelier {
    pub const NAME: &'static str = "Atelier";
    pub const IDENTIFIER: &'static str = "org.teamfireworks.Atelier";

    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            screen: Screen::Home(cx.new(|cx| Home::new(window, cx))),
        }
    }
}

impl Render for Atelier {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        match &self.screen {
            Screen::Home(home) => home.clone().into_any_element(),
        }
    }
}
