pub mod actions;
pub mod instance_picker;
pub mod requests;

use std::collections::HashSet;

use atelier_document::Document;
use atelier_graphics::Graphics;

use crate::{instance_picker::InstancePicker, requests::Request};

pub struct Session {
    pub document: Document,
    pub graphics: Graphics,

    actions_fired: HashSet<&'static str>,
    requests: Vec<Request>,
    instance_picker: Option<InstancePicker>,
}

impl Session {
    pub fn new(document: Document, graphics: Graphics) -> Self {
        Self {
            document,
            graphics,
            actions_fired: Default::default(),
            requests: Default::default(),
            instance_picker: Default::default(),
        }
    }

    pub fn flush(&mut self) {
        self.document.flush();
        self.actions_fired.clear();
        self.requests.clear();
    }
}
