// [server] Publish/subscribe between scripts (sm.message).
// Copyright (c) 2026 The ATL Team.

package message

import (
	"atl"
	"atl/sm"
)

// [server] Sends data to every script subscribed to a key.
//
// Parameters:
//   - key: the name scripts subscribe to with message.Subscribe().
//   - data: the value to send. Pass nil for nil.
func Send(key string, data any) { atl.Cached("sm.message.send").Invoke(key, data) }

// [server] Makes the running script receive every message sent under a key.
//
// Parameters:
//   - key: the name to listen to, as used with message.Send().
//   - fn: called with the game's arguments for each message, including the data.
func Subscribe(key string, fn func(args atl.Value)) {
	atl.Cached("sm.message.subscribe").Invoke(key, sm.BindCallback(fn))
}
