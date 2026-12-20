use std::collections::{BTreeMap, btree_map::Entry};

use r_engine::Value;

#[derive(Debug)]
pub enum Shared<V> {
    Same(V),
    Mixed,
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

pub struct Merge<K, V> {
    tallies: BTreeMap<K, Tally<V>>,
}

impl<K, V> Default for Merge<K, V> {
    fn default() -> Self {
        Self {
            tallies: BTreeMap::new(),
        }
    }
}

impl<K: Ord, V: Same> Merge<K, V> {
    pub fn add(&mut self, key: K, value: V) {
        match self.tallies.entry(key) {
            Entry::Vacant(entry) => {
                entry.insert(Tally {
                    shared: Shared::Same(value),
                    count: 1,
                });
            }

            Entry::Occupied(mut entry) => {
                let tally = entry.get_mut();
                tally.count += 1;
                if let Shared::Same(existing) = &tally.shared
                    && !existing.same(&value)
                {
                    tally.shared = Shared::Mixed;
                }
            }
        }
    }

    pub fn finish(self, instances: usize) -> BTreeMap<K, Shared<V>> {
        self.tallies
            .into_iter()
            .filter(|(_, tally)| tally.count == instances)
            .map(|(key, tally)| (key, tally.shared))
            .collect()
    }
}
