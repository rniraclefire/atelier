use std::collections::HashSet;

use atelier_document::Place;
use atelier_ui::Search;
use r_engine::InstanceId;

pub struct Filter {
    visible: HashSet<InstanceId>,
}

impl Filter {
    pub fn new(place: &Place, query: &str) -> Option<Self> {
        let mut search = Search::new(query)?;
        let game = place.world().game;
        let mut filter = Self {
            visible: HashSet::new(),
        };

        let mut pending: Vec<InstanceId> = place.dom().children_of(game).iter().copied().collect();
        while let Some(id) = pending.pop() {
            pending.extend(place.dom().children_of(id).iter().copied());
            if search.matches(&place.name(id)) {
                filter.reveal(place, game, id);
            }
        }

        Some(filter)
    }

    pub fn contains(&self, id: InstanceId) -> bool {
        self.visible.contains(&id)
    }

    fn reveal(&mut self, place: &Place, game: InstanceId, id: InstanceId) {
        let mut current = Some(id);
        while let Some(id) = current.filter(|&id| id != game) {
            if !self.visible.insert(id) {
                break;
            }
            current = place.dom().parent_of(id);
        }
    }
}
