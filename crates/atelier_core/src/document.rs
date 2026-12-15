use std::cell::Ref;

use r_engine::{Dom, Reflection, instance, record::Recorder};

use crate::{Edit, Place, Selection};

pub struct Document {
    place: Place,
    selection: Selection,
    pending: Vec<Edit>,
}

impl Document {
    pub fn new(place: Place) -> Self {
        Self {
            place,
            selection: Default::default(),
            pending: Default::default(),
        }
    }

    pub fn place(&self) -> &Place {
        &self.place
    }

    pub fn dom(&self) -> Ref<'_, Dom> {
        self.place.dom()
    }

    pub fn reflection(&self) -> &Reflection {
        &self.place.reflection()
    }

    pub fn recorder(&self) -> &Recorder {
        &self.place.recorder
    }

    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    pub fn push(&mut self, edit: Edit) {
        self.pending.push(edit);
    }

    pub fn flush(&mut self) {
        for edit in std::mem::take(&mut self.pending) {
            self.apply(edit);
        }
    }

    fn apply(&mut self, edit: Edit) -> Edit {
        match edit {
            Edit::Select(ids) => Edit::Select(self.selection.replace(ids)),

            Edit::SetProperty {
                instance_id,
                name_id: property_id,
                value,
            } => {
                let old = self
                    .place()
                    .get(instance_id, property_id)
                    .unwrap_or_default();

                if let Err(error) = self.place().set(instance_id, property_id, value) {
                    log::error!("failed to set property: {error:#}");
                }

                Edit::SetProperty {
                    instance_id,
                    name_id: property_id,
                    value: old,
                }
            }

            Edit::SetAttribute { id, name, value } => {
                let old = self
                    .place()
                    .dom()
                    .get(id)
                    .and_then(|instance| instance.cold().attributes.get(name.as_bytes()).cloned())
                    .unwrap_or_default();

                if let Err(error) = self.place().set_attribute(id, name.clone(), value) {
                    log::error!("failed to set attribute: {error:#}");
                }

                Edit::SetAttribute {
                    id,
                    name,
                    value: old,
                }
            }

            Edit::AddTag { id, tag } => {
                instance::add_tag(&mut self.place().state_mut(), id, tag.clone());
                Edit::RemoveTag { id, tag }
            }

            Edit::RemoveTag { id, tag } => {
                instance::remove_tag(&mut self.place().state_mut(), id, &tag);
                Edit::AddTag { id, tag }
            }

            Edit::Batch(mut edits) => {
                for edit in std::mem::take(&mut edits) {
                    edits.push(self.apply(edit));
                }
                Edit::Batch(edits)
            }
        }
    }
}
