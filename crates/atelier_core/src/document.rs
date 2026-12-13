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

    fn apply(&mut self, edit: Edit) -> Edit {
        match edit {
            Edit::Select(ids) => Edit::Select(self.selection.replace(ids)),
        }
    }
}
