#pragma once

#include <atl.hpp>

// The messages the Lamp's halves exchange. Plain structs, encoded by field
// position, so both halves must be built from this header. Changing State
// makes old saves unreadable: loadState() then returns nothing.
namespace lamp {

struct Toggle {};

struct State {
    bool on = false;
    atl::String by;
};

} // namespace lamp
