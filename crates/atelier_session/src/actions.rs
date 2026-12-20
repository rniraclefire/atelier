use crate::Session;
pub use linkme;

pub type Enabled = fn(&Session) -> bool;
pub struct Action {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: Option<&'static str>,
    pub enabled: Enabled,
}

impl Action {
    fn default_enabled(_: &Session) -> bool {
        true
    }

    pub const fn new(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            icon: None,
            enabled: Self::default_enabled,
        }
    }

    pub const fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub const fn enabled(mut self, enabled: Enabled) -> Self {
        self.enabled = enabled;
        self
    }
}

#[linkme::distributed_slice]
pub static ACTIONS: [Action];
pub fn find_action(id: &str) -> Option<&'static Action> {
    ACTIONS.iter().find(|action| action.id == id)
}

#[macro_export]
macro_rules! actions {
    ($($(#[$meta:meta])* $vis:vis static $name:ident = $value:expr;)+) => {
        $(
            $(#[$meta])*
            #[$crate::actions::linkme::distributed_slice($crate::actions::ACTIONS)]
            #[linkme(crate = $crate::actions::linkme)]
            $vis static $name: $crate::actions::Action = $value;
        )+
    };
}

impl Session {
    pub fn fire_action(&mut self, action: &Action) {
        self.actions_fired.insert(action.id);
    }

    pub fn is_action_fired(&self, action: &Action) -> bool {
        self.actions_fired.contains(action.id)
    }
}
