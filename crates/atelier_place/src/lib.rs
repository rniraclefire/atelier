pub mod command;
pub mod compound;
pub mod data_type;
mod export;
pub mod history;
pub mod number;
pub mod session;
pub mod value;
pub mod version;

use crate::{data_type::DataType, version::DomVersion};
use std::{
    cell::{Ref, RefMut},
    path::Path,
};

pub struct Place {
    emulator: r_engine::Emulator,
}

impl Place {
    pub fn open(path: &Path, options: r_engine::Options) -> anyhow::Result<Self> {
        let engine = r_engine::Engine::new(r_engine::Options {
            mode: "edit".into(),
            ..options
        })
        .map_err(anyhow::Error::msg)?;

        let emulator = r_engine::Emulator::start(engine, &r_engine::mount::ProjectSpec::default())
            .map_err(anyhow::Error::msg)?;

        let place = Self { emulator };

        r_engine::project::load_snapshot(place.engine(), path, place.world().game)
            .map_err(anyhow::Error::msg)?;
        Ok(place)
    }

    pub fn engine(&self) -> &r_engine::Engine {
        &self.emulator.engine
    }

    pub fn reflection(&self) -> &r_engine::Reflection {
        &self.engine().reflection
    }

    pub fn world(&self) -> r_engine::World {
        self.engine().world()
    }

    pub fn state(&self) -> Ref<'_, r_engine::State> {
        self.engine().state.borrow()
    }

    pub fn state_mut(&self) -> RefMut<'_, r_engine::State> {
        self.engine().state.borrow_mut()
    }

    pub fn hooks(&self) -> Ref<'_, r_engine::Hooks> {
        self.engine().hooks.borrow()
    }

    pub fn dom(&self) -> Ref<'_, r_engine::Dom> {
        Ref::map(self.state(), |state| &state.dom)
    }

    pub fn dom_version(&self) -> DomVersion {
        DomVersion::of(&self.dom())
    }

    pub fn name(&self, id: r_engine::InstanceId) -> String {
        self.dom()
            .get(id)
            .map(|instance| instance.name.to_str_lossy().to_string())
            .unwrap_or_default()
    }

    pub fn class_id(&self, id: r_engine::InstanceId) -> r_engine::ClassId {
        self.dom().class_of(id)
    }

    pub fn class_name(&self, id: r_engine::InstanceId) -> &str {
        &self.reflection().class(self.class_id(id)).name
    }

    pub fn full_name(&self, id: r_engine::InstanceId) -> String {
        self.dom().full_name(self.reflection(), id)
    }

    pub fn parent(&self, id: r_engine::InstanceId) -> Option<r_engine::InstanceId> {
        self.dom().parent_of(id)
    }

    pub fn children(&self, id: r_engine::InstanceId) -> Vec<r_engine::InstanceId> {
        self.dom().children_of(id).to_vec()
    }

    pub fn sorted_children(&self, id: r_engine::InstanceId) -> Vec<r_engine::InstanceId> {
        let mut children = self.children(id);
        children.sort_by_cached_key(|&child| (self.class_name(child), self.name(child)));
        children
    }

    pub fn has_children(&self, id: r_engine::InstanceId) -> bool {
        !self.dom().children_of(id).is_empty()
    }

    pub fn service(&self, class: r_engine::ClassId) -> Option<r_engine::InstanceId> {
        self.dom().find_child_of_class(self.world().game, class)
    }

    pub fn insert(
        &self,
        parent: r_engine::InstanceId,
        class: r_engine::ClassId,
    ) -> anyhow::Result<r_engine::InstanceId> {
        let name = &self.reflection().class(class).name;
        r_engine::instance::new_instance(
            &mut self.state_mut(),
            self.reflection(),
            &self.hooks(),
            name,
            Some(parent),
        )
        .map_err(|error| anyhow::anyhow!("couldn't insert {name}: {error:?}"))
    }

    pub fn get(&self, id: r_engine::InstanceId, name: r_engine::NameId) -> Option<r_engine::Value> {
        let engine = self.engine();
        let lua: &r_engine::mlua::Lua = &self.emulator.lua;
        let getter = engine
            .behaviors
            .borrow()
            .find_getter(&engine.reflection, self.class_id(id), name)
            .cloned();

        match getter {
            Some(getter) => getter(lua, &self.emulator.engine, id)
                .ok()
                .map(|value| r_engine::lua::convert::from_lua(&value)),
            None => self.dom().raw_get(id, name).cloned(),
        }
    }

    pub fn set(
        &self,
        id: r_engine::InstanceId,
        name: r_engine::NameId,
        value: r_engine::Value,
    ) -> anyhow::Result<()> {
        let engine = self.engine();
        let lua: &r_engine::mlua::Lua = &self.emulator.lua;
        let setter = engine
            .behaviors
            .borrow()
            .find_setter(&engine.reflection, self.class_id(id), name)
            .cloned();

        match setter {
            Some(setter) => {
                let value = r_engine::lua::convert::to_lua(lua, engine, &value)
                    .map_err(|error| anyhow::anyhow!("{error}"))?;
                setter(lua, &self.emulator.engine, id, value)
                    .map_err(|flow| anyhow::anyhow!("{flow:?}"))?;
            }
            None => {
                r_engine::instance::raw_set(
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

    pub fn get_as<T: DataType>(&self, id: r_engine::InstanceId, name: r_engine::NameId) -> Option<T> {
        T::from_value(&self.get(id, name)?)
    }

    pub fn set_as<T: DataType>(
        &self,
        id: r_engine::InstanceId,
        name: r_engine::NameId,
        value: T,
    ) -> anyhow::Result<()> {
        self.set(id, name, value.into_value())
    }

    pub fn rename(&self, id: r_engine::InstanceId, name: &str) -> anyhow::Result<()> {
        let name_id = self
            .reflection()
            .name_id("Name")
            .ok_or_else(|| anyhow::anyhow!("no Name property"))?;
        self.set(id, name_id, r_engine::Value::String(name.into()))
    }

    pub fn set_parent(
        &self,
        ids: &[r_engine::InstanceId],
        parent: Option<r_engine::InstanceId>,
    ) -> anyhow::Result<()> {
        let mut state = self.state_mut();
        let hooks = self.hooks();
        for &id in ids {
            r_engine::instance::set_parent(&mut state, self.reflection(), &hooks, id, parent)
                .map_err(|error| anyhow::anyhow!("couldn't set parent of {id:?}: {error:?}"))?;
        }
        Ok(())
    }

    pub fn can_reparent(&self, id: r_engine::InstanceId) -> bool {
        let dom = self.dom();
        let Some(instance) = dom.get(id) else {
            return false;
        };
        let class = self.reflection().class(instance.class);
        !class.service
            && class.parent_lock != r_engine::reflection::ParentLock::Class
            && !instance.has(r_engine::dom::flags::PARENT_LOCKED)
    }

    pub fn can_reparent_to(&self, id: r_engine::InstanceId, parent: r_engine::InstanceId) -> bool {
        self.can_reparent(id) && id != parent && !self.is_descendant_of(parent, id)
    }

    pub fn is_descendant_of(&self, id: r_engine::InstanceId, ancestor: r_engine::InstanceId) -> bool {
        self.dom().is_descendant_of(id, ancestor)
    }

    pub fn is_a(&self, id: r_engine::InstanceId, class: &str) -> bool {
        self.reflection().is_a(self.class_id(id), class)
    }

    pub fn exists(&self, id: r_engine::InstanceId) -> bool {
        self.dom().get(id).is_some()
    }

    pub fn is_in_game(&self, id: r_engine::InstanceId) -> bool {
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
}
