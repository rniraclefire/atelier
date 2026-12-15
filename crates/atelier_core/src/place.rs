use std::{
    cell::{Ref, RefMut},
    path::Path,
    rc::Rc,
};

use anyhow::{Error, Result, anyhow};
use r_engine::{project::load_snapshot, record::Recorder, reflection::ClassInfo, *};

pub struct Place {
    emulator: Emulator,
    pub recorder: Recorder,
}

impl Place {
    pub fn open(path: &Path) -> Result<Self> {
        let engine = Engine::new(Default::default()).map_err(Error::msg)?;
        let emulator = Emulator::start(engine, &Default::default()).map_err(Error::msg)?;
        load_snapshot(&emulator.engine, path, emulator.engine.world().game).map_err(Error::msg)?;

        let recorder = Recorder::install(&emulator.engine, 120.0);
        recorder.stream_with(Default::default());

        Ok(Self { emulator, recorder })
    }

    pub(crate) fn engine(&self) -> &Engine {
        &self.emulator.engine
    }

    pub fn engine_rc(&self) -> Rc<Engine> {
        self.emulator.engine.clone()
    }

    pub fn reflection(&self) -> &Reflection {
        &self.engine().reflection
    }

    pub fn state(&self) -> Ref<'_, State> {
        self.engine().state.borrow()
    }

    pub(crate) fn state_mut(&self) -> RefMut<'_, State> {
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

    pub fn class_of(&self, id: InstanceId) -> ClassId {
        self.dom().class_of(id)
    }

    pub fn class(&self, id: InstanceId) -> &ClassInfo {
        &self.reflection().class(self.class_of(id))
    }

    pub fn get(&self, id: InstanceId, name: NameId) -> Option<Value> {
        let engine = &self.emulator.engine;
        let lua: &mlua::Lua = &self.emulator.lua;
        let getter = engine
            .behaviors
            .borrow()
            .find_getter(&engine.reflection, self.class_of(id), name)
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
            .find_setter(&engine.reflection, self.class_of(id), name)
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
                    self.reflection(),
                    &self.hooks(),
                    id,
                    name,
                    value,
                );
            }
        }

        Ok(())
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
