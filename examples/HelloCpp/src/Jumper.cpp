#include <atl.hpp>

using namespace sm;

// One ShapeClass holds both sides. On a host they share this object, so keep
// members to one side (readyAt_ is server-only) or use a split class like Lamp.
class Jumper : public ShapeClass {
public:
    // Only callbacks you override exist on the game-side class. Defining this
    // one is what makes the part interactable.
    bool client_canInteract(Character) override {
        gui::interaction("Use", "Jump");
        return true;
    }

    void client_onInteract(Character, bool pressed) override {
        if (pressed) network().sendToServer("sv_jump");
    }

    // Network targets take the sent data and the sender, converted by type.
    void sv_jump(atl::Value, Player sender) {
        int now = game::serverTick();
        if (now < readyAt_) return;
        readyAt_ = now + 40;

        Body body = shape().body();
        body.applyImpulse({0, 0, body.mass() * 8}, true);
        log::info("{} launched {} kg", sender.name(), body.mass());
    }

private:
    int readyAt_ = 0;
};
// Methods the game calls by name, like sendToServer targets, have to be registered.
ATL_CLASS(Jumper).method<&Jumper::sv_jump>("sv_jump");
