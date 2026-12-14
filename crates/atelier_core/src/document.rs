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

    fn apply(&mut self, edit: Edit) -> Option<Edit> {
        match edit {
            Edit::Select(ids) => Some(Edit::Select(self.selection.replace(ids))),

            Edit::SetProperty {
                instance_id,
                name_id: property_id,
                value,
            } => {
                let old = self.place().get(instance_id, property_id);

                if let Err(error) = self.place().set(instance_id, property_id, value) {
                    log::error!("failed to set property: {error:#}");
                }

                old.map(|value| Edit::SetProperty {
                    instance_id,
                    name_id: property_id,
                    value,
                })
            }
        }
    }
}
