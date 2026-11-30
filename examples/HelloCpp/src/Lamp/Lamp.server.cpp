#include "Lamp.hpp"

using namespace sm;

// A split class: this half only exists on the server, so its callbacks drop
// the server_ prefix (onCreate is server_onCreate).
class LampServer : public ServerShapeClass {
public:
    void onCreate() override {
        if (auto saved = loadState<lamp::State>()) state_ = *saved;
        apply();
    }

    void onToggle(const lamp::Toggle &, Player sender) {
        state_ = {!state_.on, sender.name()};
        apply();
        saveState(state_);
    }

private:
    void apply() {
        interactable().setActive(state_.on);
        shape().setColor(Color::rgb(state_.on ? 0xffd23f : 0x555555));
        // Typed setClientData: the latest value is kept and sent to players who join later.
        network().sync(state_);
    }

    lamp::State state_;
};
// Both halves register under "Lamp", the classname in the shapeset.
// .on<> routes a message type to its handler, by the handler's parameter.
ATL_SERVER_CLASS(Lamp, LampServer).on<&LampServer::onToggle>();
