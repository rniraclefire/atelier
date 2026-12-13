use atelier_place::{Place, command::Command, session::Session};

struct Pick {
    ids: Vec<r_engine::InstanceId>,
    name: r_engine::NameId,
    class: Box<str>,
}

#[derive(Default)]
pub struct Picker {
    pick: Option<Pick>,
}

impl Picker {
    pub fn is_active(&self) -> bool {
        self.pick.is_some()
    }

    pub fn is_picking(&self, name: r_engine::NameId) -> bool {
        self.pick.as_ref().is_some_and(|pick| pick.name == name)
    }

    pub fn accepts(&self, place: &Place, target: r_engine::InstanceId) -> bool {
        self.pick
            .as_ref()
            .is_some_and(|pick| place.is_a(target, &pick.class))
    }

    pub fn toggle(&mut self, ids: &[r_engine::InstanceId], name: r_engine::NameId, class: Box<str>) {
        self.pick = match self.pick.take() {
            Some(pick) if pick.name == name => None,
            _ => Some(Pick {
                ids: ids.to_vec(),
                name,
                class,
            }),
        };
    }

    pub fn cancel(&mut self) {
        self.pick = None;
    }

    pub fn pick(&mut self, session: &mut Session, target: r_engine::InstanceId) {
        if !self.accepts(session.place(), target) {
            return;
        }

        let Some(Pick { ids, name, .. }) = self.pick.take() else {
            return;
        };

        session.push(Command::Batch(
            ids.into_iter()
                .map(|id| Command::SetProperty {
                    id,
                    name,
                    value: r_engine::Value::Instance(target),
                })
                .collect(),
        ));
    }
}
