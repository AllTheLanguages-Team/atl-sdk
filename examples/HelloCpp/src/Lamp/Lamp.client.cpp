#include "Lamp.hpp"

using namespace sm;

// The client half: a separate object from the server half even on a host, so
// state_ here is always a copy of what the server synced.
class LampClient : public ClientShapeClass {
public:
    bool canInteract(Character) override {
        atl::String label = state_.on ? "Turn off" : "Turn on";
        if (!state_.by.empty()) label += atl::format(" (last: {})", state_.by);
        gui::interaction("Use", label);
        return true;
    }

    void onInteract(Character, bool pressed) override {
        if (pressed) network().send(lamp::Toggle{});
    }

    void onState(const lamp::State &state) { state_ = state; }

private:
    lamp::State state_;
};
ATL_CLIENT_CLASS(Lamp, LampClient).on<&LampClient::onState>();
