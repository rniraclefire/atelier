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
