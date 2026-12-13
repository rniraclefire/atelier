use crate::explorer::query::Query;
use atelier_place::{Place, version::DomVersion};
use std::collections::{HashMap, HashSet};

pub struct Search {
    source: String,
    dom_version: DomVersion,
    pub roots: Vec<r_engine::InstanceId>,
    pub matches: Vec<r_engine::InstanceId>,
    pub matched: HashSet<r_engine::InstanceId>,
    pub children: HashMap<r_engine::InstanceId, Vec<r_engine::InstanceId>>,
}

impl Search {
    pub fn new(place: &Place, source: &str) -> Option<Self> {
        let query = Query::parse(source)?;
        let mut search = Self {
            source: source.to_owned(),
            dom_version: place.dom_version(),
            roots: Vec::new(),
            matches: Vec::new(),
            matched: HashSet::new(),
            children: HashMap::new(),
        };

        let roots = place
            .children(place.world().game)
            .into_iter()
            .filter(|&id| search.visit(place, &query, id))
            .collect();
        search.roots = roots;

        Some(search)
    }

    pub fn is_stale(&self, place: &Place, source: &str) -> bool {
        self.source != source || self.dom_version != place.dom_version()
    }

    pub fn is_match(&self, id: r_engine::InstanceId) -> bool {
        self.matched.contains(&id)
    }

    fn visit(&mut self, place: &Place, query: &Query, id: r_engine::InstanceId) -> bool {
        let matched = query.matches(place, id);
        if matched {
            self.matches.push(id);
            self.matched.insert(id);
        }

        let children: Vec<_> = place
            .sorted_children(id)
            .into_iter()
            .filter(|&child| self.visit(place, query, child))
            .collect();

        let visible = matched || !children.is_empty();
        if visible {
            self.children.insert(id, children);
        }

        visible
    }
}
