// The network encoding of typed messages under the atl_wire_base64 build tag: base64.
// Copyright (c) 2026 The ATL Team.

//go:build atl_wire_base64

package wire

// True when network messages are COBS-encoded rather than base64.
const Cobs = false
