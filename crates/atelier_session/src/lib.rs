pub mod actions;

use std::collections::HashSet;

use atelier_document::Document;
use atelier_graphics::Graphics;

use crate::actions::Action;

pub struct PickTarget {}

pub struct Session {
    pub document: Document,
    pub graphics: Graphics,
    pub actions_fired: HashSet<&'static str>,
    pub pick_target: Option<PickTarget>,
}

impl Session {
    pub fn new(document: Document, graphics: Graphics) -> Self {
        Self {
            document,
            graphics,
            actions_fired: Default::default(),
            pick_target: Default::default(),
        }
    }

    pub fn fire_action(&mut self, action: &Action) {
        self.actions_fired.insert(action.id);
    }

    pub fn is_action_fired(&self, action: &Action) -> bool {
        self.actions_fired.contains(action.id)
    }

    pub fn flush(&mut self) {
        self.document.flush();
        self.actions_fired.clear();
    }
}
