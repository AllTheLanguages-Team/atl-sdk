#include "atl.h"

// Every Lua value is an atl_value handle owned by you: atl_free it when done.
// A call is atl_begin(), then the atl_arg_* arguments, then atl_call_*; the
// results come back through atl_result*.

static void log_lua_string(atl_value s) {
    char buf[256];
    int len = atl_to_string(s, buf, sizeof buf);
    atl_raw_log(buf, len < (int)sizeof buf ? len : (int)sizeof buf);
}

// Mod-wide code: exports with the game's callback names run once the mod loads.
ATL_EXPORT(server_onCreate)
void server_onCreate(void) { atl_log("Hello C is running on the server"); }

ATL_EXPORT(client_onCreate)
void client_onCreate(void) { atl_log("Hello C is running on the client"); }

// Any other export can be called from Lua and other mods (see Scripts/Adder.lua).
ATL_EXPORT(add)
int add(int a, int b) { return a + b; }

// A script class is a set of exports named <Class>_<callback>. Each gets the Lua
// `self` and an `args` table holding the callback's arguments from index 1.
// Returning an atl_value hands it back to the game as the callback's result.
ATL_EXPORT(Jumper_client_canInteract)
atl_value Jumper_client_canInteract(atl_value self, atl_value args) {
    (void)self;
    (void)args;

    atl_begin();
    atl_arg_str("Use");
    atl_arg_bool(1);
    atl_call_global("sm.gui.getKeyBinding");
    atl_value key = atl_result(0);

    atl_begin();
    atl_arg_str("");
    atl_arg(key);
    atl_arg_str("Jump");
    atl_call_global("sm.gui.setInteractionText");
    atl_free(key);

    return atl_bool(1);
}

ATL_EXPORT(Jumper_client_onInteract)
void Jumper_client_onInteract(atl_value self, atl_value args) {
    atl_value state = atl_get_index(args, 2);
    int pressed = atl_to_bool(state);
    atl_free(state);
    if (!pressed) return;

    atl_value network = atl_get_field(self, "network");
    atl_begin();
    atl_arg_str("sv_jump");
    atl_call_method(network, "sendToServer");
    atl_free(network);
}

// self.network:sendToServer("sv_jump") lands here: args[1] is the data, args[2] the sender.
ATL_EXPORT(Jumper_sv_jump)
void Jumper_sv_jump(atl_value self, atl_value args) {
    atl_begin();
    atl_call_global("sm.game.getServerTick");
    double now = atl_result_number(0);
    if (now < atl_get_number(self, "readyAt")) return;
    atl_set_number(self, "readyAt", now + 40); // per part, unlike a C global

    atl_value shape = atl_get_field(self, "shape");
    atl_begin();
    atl_call_method(shape, "getBody");
    atl_value body = atl_result(0);
    atl_free(shape);

    atl_begin();
    atl_call_method(body, "getMass");
    double mass = atl_result_number(0);

    atl_begin();
    atl_arg_number(0);
    atl_arg_number(0);
    atl_arg_number(mass * 8);
    atl_call_global("sm.vec3.new");
    atl_value impulse = atl_result(0);

    atl_begin();
    atl_arg(body);
    atl_arg(impulse);
    atl_arg_bool(1);
    atl_call_global("sm.physics.applyImpulse");
    atl_free(impulse);
    atl_free(body);

    atl_value sender = atl_get_index(args, 2);
    atl_begin();
    atl_call_method(sender, "getName");
    atl_value name = atl_result(0);
    atl_free(sender);

    atl_begin();
    atl_arg_str("%s launched %.0f kg");
    atl_arg(name);
    atl_arg_number(mass);
    if (atl_call_global("string.format") > 0) {
        atl_value line = atl_result(0);
        log_lua_string(line);
        atl_free(line);
    }
    atl_free(name);
}
