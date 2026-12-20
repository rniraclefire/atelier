use std::{
    cell::{Ref, RefMut},
    path::Path,
    rc::Rc,
};

use anyhow::{Error, Result, anyhow};
use r_engine::{project::load_snapshot, record::Recorder, reflection::ClassInfo, *};

use crate::REFLECTION;

pub struct Place {
    emulator: Emulator,
    pub recorder: Recorder,
}

impl Place {
    pub fn open(path: &Path) -> Result<Self> {
        let engine = Engine::new(Default::default()).map_err(Error::msg)?;
        let emulator = Emulator::start(engine, &Default::default()).map_err(Error::msg)?;
        load_snapshot(&emulator.engine, path, emulator.engine.world().game).map_err(Error::msg)?;

        let recorder = Recorder::install(&emulator.engine, 60.0);
        recorder.stream_with(Default::default());

        Ok(Self { emulator, recorder })
    }

    pub fn engine(&self) -> &Engine {
        &self.emulator.engine
    }

    pub fn engine_rc(&self) -> Rc<Engine> {
        self.emulator.engine.clone()
    }

    #[deprecated = "use the REFLECTION static instead"]
    pub fn reflection(&self) -> &Reflection {
        &REFLECTION
    }

    pub fn state(&self) -> Ref<'_, State> {
        self.engine().state.borrow()
    }

    pub fn state_mut(&self) -> RefMut<'_, State> {
        self.engine().state.borrow_mut()
    }

    pub fn hooks(&self) -> Ref<'_, Hooks> {
        self.engine().hooks.borrow()
    }

    pub fn dom(&self) -> Ref<'_, Dom> {
        Ref::map(self.state(), |state| &state.dom)
    }

    pub fn world(&self) -> World {
        self.engine().world()
    }

    pub fn name(&self, id: InstanceId) -> String {
        self.dom()
            .get(id)
            .map(|instance| instance.name.to_str_lossy().into_owned())
            .unwrap_or_default()
    }

    pub fn class_id(&self, id: InstanceId) -> ClassId {
        self.dom().class_of(id)
    }

    pub fn class_of(&self, id: InstanceId) -> &ClassInfo {
        REFLECTION.class(self.class_id(id))
    }

    pub fn get(&self, id: InstanceId, name: NameId) -> Option<Value> {
        let engine = &self.emulator.engine;
        let lua: &mlua::Lua = &self.emulator.lua;
        let getter = engine
            .behaviors
            .borrow()
            .find_getter(&engine.reflection, self.class_id(id), name)
            .cloned();

        match getter {
            Some(getter) => getter(lua, engine, id)
                .ok()
                .map(|value| lua::convert::from_lua(&value)),
            None => self.dom().raw_get(id, name).cloned(),
        }
    }

    pub fn set(&self, id: InstanceId, name: NameId, value: Value) -> Result<()> {
        let engine = &self.emulator.engine;
        let lua: &mlua::Lua = &self.emulator.lua;
        let setter = engine
            .behaviors
            .borrow()
            .find_setter(&engine.reflection, self.class_id(id), name)
            .cloned();

        match setter {
            Some(setter) => {
                let value = lua::convert::to_lua(lua, engine, &value)
                    .map_err(|error| anyhow!("{error}"))?;

                setter(lua, engine, id, value).map_err(|flow| anyhow!("{flow:?}"))?;
            }

            None => {
                instance::raw_set(
                    &mut self.state_mut(),
                    &REFLECTION,
                    &self.hooks(),
                    id,
                    name,
                    value,
                );
            }
        }

        Ok(())
    }

    pub fn parent(&self, id: InstanceId) -> Option<InstanceId> {
        self.dom().parent_of(id)
    }

    pub fn set_parent(&self, ids: &[InstanceId], parent: Option<InstanceId>) -> Result<()> {
        let mut state = self.state_mut();
        let hooks = self.hooks();
        for &id in ids {
            instance::set_parent(&mut state, &REFLECTION, &hooks, id, parent)
                .map_err(|error| anyhow::anyhow!("couldn't set parent of {id:?}: {error:?}"))?;
        }
        Ok(())
    }

    pub fn insert(&self, parent: InstanceId, class: ClassId) -> Result<InstanceId> {
        let name = &REFLECTION.class(class).name;
        instance::new_instance(
            &mut self.state_mut(),
            &REFLECTION,
            &self.hooks(),
            name,
            Some(parent),
        )
        .map_err(|error| anyhow::anyhow!("couldn't insert {name}: {error:?}"))
    }

    pub fn can_reparent(&self, id: InstanceId) -> bool {
        let dom = self.dom();
        let Some(instance) = dom.get(id) else {
            return false;
        };
        let class = REFLECTION.class(instance.class);
        !class.service
            && class.parent_lock != reflection::ParentLock::Class
            && !instance.has(dom::flags::PARENT_LOCKED)
    }

    pub fn can_reparent_to(&self, id: InstanceId, parent: InstanceId) -> bool {
        self.can_reparent(id) && id != parent && !self.is_descendant_of(parent, id)
    }

    pub fn is_descendant_of(&self, id: InstanceId, ancestor: InstanceId) -> bool {
        self.dom().is_descendant_of(id, ancestor)
    }

    pub fn is_a(&self, id: InstanceId, class: &str) -> bool {
        REFLECTION.is_a(self.class_id(id), class)
    }

    pub fn exists(&self, id: InstanceId) -> bool {
        self.dom().get(id).is_some()
    }

    pub fn is_in_game(&self, id: InstanceId) -> bool {
        let game = self.world().game;
        let mut current = Some(id);
        while let Some(ancestor) = current {
            if ancestor == game {
                return true;
            }
            current = self.parent(ancestor);
        }
        false
    }

    pub fn attributes(&self, id: InstanceId) -> Vec<(Str, Value)> {
        self.dom()
            .get(id)
            .map(|instance| instance.cold().attributes.as_slice().to_vec())
            .unwrap_or_default()
    }

    pub fn set_attribute(&self, id: InstanceId, name: Str, value: Value) -> Result<()> {
        if let Some(message) = lua::instance::attribute_name_error(name.as_bytes()) {
            return Err(anyhow!("{}", String::from_utf8_lossy(&message)));
        }

        lua::instance::set_attribute(self.engine(), id, name, value);
        Ok(())
    }

    pub fn tags(&self, id: InstanceId) -> Vec<Str> {
        self.dom()
            .get(id)
            .map(|instance| instance.cold().tags.to_vec())
            .unwrap_or_default()
    }
}
