// Container transactions (sm.container).
// Copyright (c) 2026 The ATL Team.

package container

import "atl"

// [server] Runs a function as one container transaction: the Container.Collect() and
// Container.Spend() calls inside it apply together, or not at all.
//
// Parameters:
//   - body: the function that makes the changes.
//
// Returns: false if the transaction couldn't start or didn't apply.
func Transaction(body func()) bool {
	if !atl.CallAs[bool](atl.Cached("sm.container.beginTransaction")) {
		return false
	}
	body()
	return atl.CallAs[bool](atl.Cached("sm.container.endTransaction"))
}

// [server] Cancels the transaction that's running, so none of its changes apply.
func AbortTransaction() { atl.Cached("sm.container.abortTransaction").Invoke() }
