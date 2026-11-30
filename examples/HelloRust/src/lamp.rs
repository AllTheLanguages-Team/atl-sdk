use atl::prelude::*;

// The messages the Lamp's halves exchange, encoded by field position. Changing
// State makes old saves unreadable: load_state() then returns None.
#[derive(Message)]
pub struct Toggle;

#[derive(Message, Clone, Default)]
pub struct State {
    pub on: bool,
    pub by: String,
}

#[derive(Default)]
pub struct LampServer {
    state: State,
}

// A split class: this half only exists on the server, so its callbacks drop
// the server_ prefix. Both halves register under "Lamp", the shapeset's classname,
// and on(...) routes each message type to its handler.
#[atl::server("Lamp", on(on_toggle))]
impl ServerShapeClass for LampServer {
    fn on_create(&mut self) {
        if let Some(saved) = self.load_state::<State>() {
            self.state = saved;
        }
        self.apply();
    }
}

impl LampServer {
    fn on_toggle(&mut self, _: &Toggle, sender: Player) {
        self.state = State { on: !self.state.on, by: sender.name() };
        self.apply();
        self.save_state(&self.state);
    }

    fn apply(&self) {
        self.interactable().set_active(self.state.on);
        self.shape().set_color(Color::rgb(if self.state.on { 0xffd23f } else { 0x555555 }));
        // Typed set_client_data: the latest value is kept and sent to players who join later.
        self.network().sync(&self.state, 1);
    }
}

// A separate object from the server half even on a host, so `state` here is
// always a copy of what the server synced.
#[derive(Default)]
pub struct LampClient {
    state: State,
}

#[atl::client("Lamp", on(on_state))]
impl ClientShapeClass for LampClient {
    fn can_interact(&mut self, _: Character) -> bool {
        let mut label = String::from(if self.state.on { "Turn off" } else { "Turn on" });
        if !self.state.by.is_empty() {
            label += &format!(" (last: {})", self.state.by);
        }
        gui::interaction("Use", &label);
        true
    }

    fn on_interact(&mut self, _: Character, pressed: bool) {
        if pressed {
            self.network().send(&Toggle);
        }
    }
}

impl LampClient {
    fn on_state(&mut self, state: &State) {
        self.state = state.clone();
    }
}
