pub mod actions;
mod session;

use std::collections::HashSet;

use atelier_document::Document;
use atelier_graphics::Graphics;
pub use session::Session;

use crate::actions::Action;

pub struct Host {
    pub document: Document,
    pub session: Session,
    pub graphics: Graphics,
    pub actions_fired: HashSet<&'static str>,
}

impl Host {
    pub fn new(document: Document, session: Session, graphics: Graphics) -> Self {
        Self {
            document,
            session,
            graphics,
            actions_fired: Default::default(),
        }
    }

    pub fn fire_action(&mut self, action: Action) {
        self.actions_fired.insert(action.id);
    }

    pub fn is_action_fired(&self, action: Action) -> bool {
        self.actions_fired.contains(action.id)
    }
}
