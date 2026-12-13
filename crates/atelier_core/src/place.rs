use std::{cell::Ref, path::Path};

use anyhow::{Error, Result};
use r_engine::{
    Dom, Emulator, Engine, InstanceId, Reflection, World, project::load_snapshot,
    reflection::ClassInfo,
};

pub struct Place {
    emulator: Emulator,
}

impl Place {
    pub fn open(path: &Path) -> Result<Self> {
        let engine = Engine::new(Default::default()).map_err(Error::msg)?;
        let emulator = Emulator::start(engine, &Default::default()).map_err(Error::msg)?;
        load_snapshot(&emulator.engine, path, emulator.engine.world().game).map_err(Error::msg)?;
        Ok(Self { emulator })
    }

    pub(crate) fn engine(&self) -> &Engine {
        &self.emulator.engine
    }

    pub fn reflection(&self) -> &Reflection {
        &self.engine().reflection
    }

    pub fn dom(&self) -> Ref<'_, Dom> {
        Ref::map(self.engine().state.borrow(), |state| &state.dom)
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

    pub fn class(&self, id: InstanceId) -> &ClassInfo {
        &self.reflection().class(self.dom().class_of(id))
    }
}
