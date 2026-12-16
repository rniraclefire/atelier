use r_engine::record::*;
use r_object::scene::typed_delta::*;

// WHY ARE YOU PRIVATE?
// https://github.com/Anime-Vanguards/r-interface/blob/6a9415b9be931c2054510cedaaf14c32e0fe55e3/native/src/play/mod.rs#L3469
pub fn convert_typed_delta_into(frame: LiveDeltaFrame, dst: &mut TypedDeltaFrame) {
    dst.frame = frame.frame;
    dst.time = frame.time;
    dst.instances.clear();
    if frame.instances.is_empty() && dst.instances.capacity() > 512 {
        dst.instances = Vec::new();
    } else {
        dst.instances
            .extend(frame.instances.into_iter().map(|inst| TypedDeltaInstance {
                record_id: inst.record_id,
                parent_record: inst.parent_record,
                parent_folder: inst.parent_folder,
                create_folder: inst.create_folder.map(|f| TypedDeltaFolder {
                    class_name: f.class_name,
                    name: f.name,
                }),
                class_name: inst.class_name,
                name: inst.name,
                path: inst.path,
                properties: inst.properties,
                inline_refs: inst.inline_refs,
            }));
    }
    dst.file_roots.clear();
    dst.file_roots.extend(frame.file_roots);
    dst.refs.clear();
    dst.refs
        .extend(frame.refs.into_iter().map(|r| TypedDeltaRef {
            source_record: r.source_record,
            property: r.property,
            target_record: r.target_record,
        }));
    dst.actions.clear();
    dst.actions
        .extend(frame.actions.into_iter().map(|action| match action {
            DeltaAction::Set {
                at,
                target,
                property,
                value,
            } => TypedDeltaAction::Set {
                at,
                target: match target {
                    DeltaTarget::Record(id) => TypedDeltaTarget::Record(id),
                    DeltaTarget::Lighting => TypedDeltaTarget::Lighting,
                    DeltaTarget::Clouds => TypedDeltaTarget::Clouds,
                    DeltaTarget::StarterGui => TypedDeltaTarget::StarterGui,
                },
                property,
                value: match value {
                    DeltaValue::Null => TypedDeltaValue::Null,
                    DeltaValue::Bool(b) => TypedDeltaValue::Bool(b),
                    DeltaValue::Int(i) => TypedDeltaValue::Int(i),
                    DeltaValue::Uint(u) => TypedDeltaValue::Uint(u),
                    DeltaValue::Float(f) => TypedDeltaValue::Float(f),
                    DeltaValue::String(s) => TypedDeltaValue::String(s),
                    DeltaValue::Json(v) => TypedDeltaValue::Json(v),
                },
            },
            DeltaAction::SetRef {
                at,
                record_id,
                property,
                target_record,
            } => TypedDeltaAction::SetRef {
                at,
                record_id,
                property,
                target_record,
            },
            DeltaAction::Enabled {
                at,
                record_id,
                class,
                enabled,
            } => TypedDeltaAction::Enabled {
                at,
                record_id,
                class,
                enabled,
            },
            DeltaAction::TimeScale {
                at,
                record_id,
                class,
                time_scale,
            } => TypedDeltaAction::TimeScale {
                at,
                record_id,
                class,
                time_scale,
            },
            DeltaAction::Emit {
                at,
                record_id,
                class,
                emit,
                cframe,
                part_size,
            } => TypedDeltaAction::Emit {
                at,
                record_id,
                class,
                emit,
                cframe,
                part_size,
            },
            DeltaAction::Clear {
                at,
                record_id,
                class,
            } => TypedDeltaAction::Clear {
                at,
                record_id,
                class,
            },
            DeltaAction::Parent {
                at,
                record_id,
                parent_record,
                parent_path,
            } => TypedDeltaAction::Parent {
                at,
                record_id,
                parent_record,
                parent_path,
            },
            DeltaAction::Stage { at, class, shown } => TypedDeltaAction::Stage { at, class, shown },
        }));
    dst.motion.clear();
    dst.motion
        .extend(frame.motion.into_iter().map(|m| TypedDeltaMotion {
            record_id: m.record_id,
            physics_from: m.physics_from,
            keys_start: m.keys_start,
            keys_len: m.keys_len,
        }));
    dst.motion_keys.clear();
    dst.motion_keys
        .extend(frame.motion_keys.into_iter().map(|k| TypedDeltaMotionKey {
            at: k.at,
            cframe: k.cframe,
        }));
    dst.camera.clear();
    dst.camera
        .extend(frame.camera.into_iter().map(|c| TypedDeltaCameraKey {
            at: c.at,
            cframe: c.cframe,
            fov: c.fov,
        }));
    dst.frames.clear();
    dst.frames.extend(frame.frames);
}
