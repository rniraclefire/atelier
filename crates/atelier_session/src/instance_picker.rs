use atelier_document::Edit;
use r_engine::{InstanceId, NameId, Value};

use crate::Session;

pub struct InstancePicker {
    pub target: InstanceId,
    pub property: NameId,
    pub class: Option<Box<str>>,
}

impl Session {
    pub fn begin_instance_picker(&mut self, instance_picker: InstancePicker) {
        self.instance_picker = Some(instance_picker);
    }

    pub fn cancel_instance_picker(&mut self) {
        self.instance_picker = None;
    }

    pub fn is_picking_instance(&mut self) -> bool {
        self.instance_picker.is_some()
    }

    pub fn pick_instance(&mut self, id: InstanceId) {
        let Some(instance_picker) = &self.instance_picker else {
            return;
        };

        let fits = instance_picker
            .class
            .as_deref()
            .is_none_or(|class| self.document.place().is_a(id, class));

        if !fits {
            return;
        }

        self.document.push(Edit::SetProperty {
            instance_id: instance_picker.target,
            name_id: instance_picker.property,
            value: Value::Instance(id),
        });

        self.instance_picker = None;
    }
}
