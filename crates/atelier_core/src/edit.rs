use r_engine::{InstanceId, NameId, Value};

pub enum Edit {
    Select(Vec<InstanceId>),

    SetProperty {
        instance_id: InstanceId,
        name_id: NameId,
        value: Value,
    },
}
