use r_engine::{ClassId, InstanceId, NameId, Str, Value};

pub enum Edit {
    Select(Vec<InstanceId>),

    Insert {
        parents: Vec<InstanceId>,
        class: ClassId,
    },

    Destroy(Vec<InstanceId>),

    Reparent {
        ids: Vec<InstanceId>,
        parent: InstanceId,
    },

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
