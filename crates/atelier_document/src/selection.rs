use std::ops::Deref;

use r_engine::InstanceId;

#[derive(Debug, Clone, Default)]
pub struct Selection(Vec<InstanceId>);

impl Selection {
    pub fn ids(&self) -> &[InstanceId] {
        &self.0
    }

    pub fn contains(&self, id: InstanceId) -> bool {
        self.0.contains(&id)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn retain(&mut self, f: impl Fn(&InstanceId) -> bool) {
        self.0.retain(f);
    }

    pub(crate) fn replace(&mut self, ids: Vec<InstanceId>) -> Vec<InstanceId> {
        std::mem::replace(&mut self.0, ids)
    }
}

impl Deref for Selection {
    type Target = [InstanceId];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'a> IntoIterator for &'a Selection {
    type IntoIter = std::slice::Iter<'a, InstanceId>;
    type Item = &'a InstanceId;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
