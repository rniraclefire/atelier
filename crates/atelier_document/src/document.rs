use std::cell::Ref;

use anyhow::Result;
use r_engine::{Dom, InstanceId, Reflection, instance, record::Recorder};

use crate::{Edit, Place, REFLECTION, Selection};

pub struct Document {
    place: Place,
    selection: Selection,

    pending: Vec<Edit>,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

impl Document {
    pub fn new(place: Place) -> Self {
        Self {
            place,
            selection: Default::default(),

            pending: Default::default(),
            undo: Default::default(),
            redo: Default::default(),
        }
    }

    pub fn place(&self) -> &Place {
        &self.place
    }

    pub fn dom(&self) -> Ref<'_, Dom> {
        self.place.dom()
    }

    #[deprecated = "use the REFLECTION static instead"]
    pub fn reflection(&self) -> &Reflection {
        &REFLECTION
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
            let recorded = !matches!(edit, Edit::Select(_));
            let before = self.selection.ids().to_vec();

            match self.apply(edit) {
                Ok(inverse) if recorded => {
                    self.undo
                        .push(Edit::Batch(vec![inverse, Edit::Select(before)]));
                    self.redo.clear();
                }
                Ok(_) => {}
                Err(error) => log::error!("failed to apply edit: {error}"),
            }
        }
    }

    pub fn undo(&mut self) {
        if let Some(edit) = self.undo.pop() {
            if let Ok(inverse) = self.apply(edit) {
                self.redo.push(inverse);
            }
        }
    }

    pub fn redo(&mut self) {
        if let Some(edit) = self.redo.pop() {
            if let Ok(inverse) = self.apply(edit) {
                self.undo.push(inverse);
            }
        }
    }

    fn restore_parents(&self, ids: &[InstanceId]) -> Edit {
        Edit::Batch(
            ids.iter()
                .filter_map(|&id| {
                    self.place.parent(id).map(|parent| Edit::Reparent {
                        ids: vec![id],
                        parent,
                    })
                })
                .collect(),
        )
    }

    fn apply(&mut self, edit: Edit) -> Result<Edit> {
        Ok(match edit {
            Edit::Select(ids) => Edit::Select(self.selection.replace(ids)),

            Edit::Insert { parents, class } => {
                let mut children = Vec::with_capacity(parents.len());
                for parent in parents {
                    match self.place.insert(parent, class) {
                        Ok(child) => children.push(child),
                        Err(error) => {
                            self.apply(Edit::Destroy(children))?;
                            return Err(error);
                        }
                    }
                }

                let previous = self.selection.replace(children.clone());
                Edit::Batch(vec![Edit::Destroy(children), Edit::Select(previous)])
            }

            Edit::Destroy(ids) => {
                let previous = self.selection.ids().to_vec();
                let restore = self.restore_parents(&ids);
                let result = self.place.set_parent(&ids, None);

                let place = &self.place;
                self.selection.retain(|&id| place.is_in_game(id));

                if let Err(error) = result {
                    self.apply(restore)?;
                    self.selection.replace(previous.to_vec());
                    return Err(error);
                }

                Edit::Batch(vec![restore, Edit::Select(previous.to_vec())])
            }

            Edit::Reparent { ids, parent } => {
                let restore = self.restore_parents(&ids);
                if let Err(error) = self.place.set_parent(&ids, Some(parent)) {
                    self.apply(restore)?;
                    return Err(error);
                }
                restore
            }

            Edit::SetProperty {
                instance_id,
                name_id: property_id,
                value,
            } => {
                let old = self
                    .place()
                    .get(instance_id, property_id)
                    .unwrap_or_default();

                self.place().set(instance_id, property_id, value)?;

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

                self.place().set_attribute(id, name.clone(), value)?;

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
                    edits.push(self.apply(edit)?);
                }
                edits.reverse();
                Edit::Batch(edits)
            }
        })
    }
}
