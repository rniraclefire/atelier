use r_engine::{InstanceId, NameId, Str, Value};

pub enum Edit {
    Select(Vec<InstanceId>),

    SetProperty {
        instance_id: InstanceId,
        name_id: NameId,
        value: Value,
    },

    SetAttribute {
        id: InstanceId,
        name: Str,
        value: Value,
    },

    AddTag {
        id: InstanceId,
        tag: Str,
    },

    RemoveTag {
        id: InstanceId,
        tag: Str,
    },

    Batch(Vec<Edit>),
}
