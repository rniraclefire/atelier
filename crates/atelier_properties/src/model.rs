use std::collections::{BTreeMap, btree_map::Entry};

use r_engine::Value;

pub struct Shared<V> {
    pub values: Vec<V>,
}

impl<V: Same> Shared<V> {
    pub fn first(&self) -> &V {
        &self.values[0]
    }

    pub fn mixed(&self) -> bool {
        self.values.iter().any(|value| !value.same(self.first()))
    }
}

pub trait Same {
    fn same(&self, other: &Self) -> bool;
}

impl Same for Value {
    fn same(&self, other: &Self) -> bool {
        Value::same(self, other)
    }
}

struct Tally<V> {
    shared: Shared<V>,
    count: usize,
}

#[derive(Default)]
pub struct Merge<K, V> {
    entries: BTreeMap<K, Vec<V>>,
}

impl<K: Ord, V> Merge<K, V> {
    pub fn add(&mut self, key: K, value: V) {
        self.entries.entry(key).or_default().push(value);
    }

    pub fn finish(self, instances: usize) -> BTreeMap<K, Shared<V>> {
        self.entries
            .into_iter()
            .filter(|(_, values)| values.len() == instances)
            .map(|(key, values)| (key, Shared { values }))
            .collect()
    }
}
