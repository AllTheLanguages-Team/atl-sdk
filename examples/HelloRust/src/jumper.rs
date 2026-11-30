use atl::prelude::*;

// One ShapeClass holds both sides. On a host they share this object, so keep
// fields to one side (ready_at is server-only) or use a split class like Lamp.
#[derive(Default)]
pub struct Jumper {
    ready_at: i32,
}

// methods(...) registers what the game calls by name, like send_to_server targets.
// Only callbacks defined in the impl exist on the game-side class; defining
// client_can_interact is what makes the part interactable.
#[atl::class(methods(sv_jump))]
impl ShapeClass for Jumper {
    fn client_can_interact(&mut self, _: Character) -> bool {
        gui::interaction("Use", "Jump");
        true
    }

    fn client_on_interact(&mut self, _: Character, pressed: bool) {
        if pressed {
            self.network().send_to_server("sv_jump", ());
        }
    }
}

impl Jumper {
    // Network targets take the sent data and the sender, converted by type.
    fn sv_jump(&mut self, _: Value, sender: Player) {
        let now = game::server_tick();
        if now < self.ready_at {
            return;
        }
        self.ready_at = now + 40;

        let body = self.shape().body();
        body.apply_impulse(Vec3::new(0.0, 0.0, body.mass() * 8.0), true, Vec3::ZERO);
        log::info!("{} launched {} kg", sender.name(), body.mass());
    }
}
