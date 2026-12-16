mod pack;

use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, Mutex},
};

use egui::*;

use crate::Theme;
use pack::ClassIconPack;

const FALLBACK_CLASS: &str = "Object";

type Cache = HashMap<u32, HashMap<String, Option<ImageSource<'static>>>>;

#[derive(Clone, Default)]
pub struct ClassIcons {
    packs: Arc<[ClassIconPack]>,
    cache: Arc<Mutex<Cache>>,
}

impl ClassIcons {
    pub fn new(user_pack: Option<&Path>) -> Self {
        let packs: Vec<ClassIconPack> = user_pack
            .and_then(ClassIconPack::load)
            .into_iter()
            .chain(ClassIconPack::built_in())
            .collect();

        Self {
            packs: packs.into(),
            cache: Arc::default(),
        }
    }

    pub fn install(&self, ctx: &Context) {
        ctx.data_mut(|data| data.insert_temp(Id::NULL, self.clone()));
    }

    pub fn of(ui: &Ui) -> Self {
        ui.ctx()
            .data(|data| data.get_temp::<Self>(Id::NULL))
            .unwrap_or_default()
    }

    pub fn get<'a>(
        &self,
        ui: &Ui,
        class: &str,
        superclasses: impl IntoIterator<Item = &'a str>,
    ) -> Option<ImageSource<'static>> {
        let target = Theme::of(ui).icon_size * ui.ctx().pixels_per_point();
        let mut cache = self
            .cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let by_class = cache.entry(target.to_bits()).or_default();

        if let Some(found) = by_class.get(class) {
            return found.clone();
        }

        let found = self
            .find(class, target)
            .or_else(|| {
                superclasses
                    .into_iter()
                    .find_map(|name| self.find(name, target))
            })
            .or_else(|| self.find(FALLBACK_CLASS, target));

        by_class.insert(class.to_owned(), found.clone());
        found
    }

    fn find(&self, class: &str, target: f32) -> Option<ImageSource<'static>> {
        self.packs.iter().find_map(|pack| pack.find(class, target))
    }
}
