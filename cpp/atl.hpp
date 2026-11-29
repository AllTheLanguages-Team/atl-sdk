// AllTheLanguages C++ SDK: include this one header to get the whole sm:: API.
//
// Side markers used throughout the SDK documentation:
//   [server]  Server only. Call it only from server code (server_* callbacks, a
//             ServerShapeClass half, or after checking sm::isServer()). The game raises
//             a Lua error when it's called on a client, which traps the mod.
//   [client]  Client only, the same way round. This tag is less complete than
//             [server]: some client-only functions are not tagged.
//   unmarked  Not server-only.
// A comment such as "All [server]" on a class or namespace also applies to every
// member, and each server-only member is tagged [server] individually as well.
// Script-class callbacks carry their side in their name: server_* callbacks only ever
// run on the server, client_* callbacks only on clients.
// Copyright (c) 2026 The ATL Team.

#pragma once

#include "atl/ai.hpp"
#include "atl/client.hpp"
#include "atl/debugdraw.hpp"
#include "atl/item.hpp"
#include "atl/render.hpp"
#include "atl/script.hpp"
#include "atl/terrain.hpp"
#include "atl/trigger.hpp"
#include "atl/util.hpp"
#include "atl/world.hpp"
