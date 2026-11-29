// Steam achievements and stats (sm.achievement; official content only). `playerIDs` defaults to everyone.
// Copyright (c) 2026 The ATL Team.

package achievement

import "atl"

// Adds to a decimal stat.
//
// Parameters:
//   - uuid: the stat's id.
//   - value: how much to add.
//   - playerIDs: the players to update. Pass nil for everyone.
func AddFloat(uuid string, value float64, playerIDs []int) {
	atl.Cached("sm.achievement.addf").Invoke(uuid, value, ids(playerIDs))
}

// Adds to a whole-number stat.
//
// Parameters:
//   - uuid: the stat's id.
//   - value: how much to add.
//   - playerIDs: the players to update. Pass nil for everyone.
func AddInt(uuid string, value int, playerIDs []int) {
	atl.Cached("sm.achievement.addi").Invoke(uuid, value, ids(playerIDs))
}

// Sets a decimal stat.
//
// Parameters:
//   - uuid: the stat's id.
//   - value: the new value.
//   - playerIDs: the players to update. Pass nil for everyone.
func SetFloat(uuid string, value float64, playerIDs []int) {
	atl.Cached("sm.achievement.setf").Invoke(uuid, value, ids(playerIDs))
}

// Sets a whole-number stat.
//
// Parameters:
//   - uuid: the stat's id.
//   - value: the new value.
//   - playerIDs: the players to update. Pass nil for everyone.
func SetInt(uuid string, value int, playerIDs []int) {
	atl.Cached("sm.achievement.seti").Invoke(uuid, value, ids(playerIDs))
}

// Sends data to an achievement's tracking context.
//
// Parameters:
//   - name: the context's name.
//   - data: a table of values for the context, as the achievement expects.
//   - playerIDs: the players to update. Pass nil for everyone.
func PushToContext(name string, data atl.Value, playerIDs []int) {
	atl.Cached("sm.achievement.pushToContext").Invoke(name, data, ids(playerIDs))
}

// nil for everyone, else the id list.
func ids(playerIDs []int) any {
	if playerIDs == nil {
		return nil
	}
	return atl.List(playerIDs)
}
