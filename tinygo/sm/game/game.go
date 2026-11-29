// Game state and settings (sm.game).
// Copyright (c) 2026 The ATL Team.

package game

import (
	"atl"
	"atl/sm"
)

// The server's tick counter.
//
// Returns: the tick.
func ServerTick() int { return atl.CallAs[int](atl.Cached("sm.game.getServerTick")) }

// The current tick. There are 40 ticks per second.
//
// Returns: the tick.
func CurrentTick() int { return atl.CallAs[int](atl.Cached("sm.game.getCurrentTick")) }

// The time of day.
//
// Returns: a fraction of the day from 0 to 1, where 0.5 is noon.
func TimeOfDay() float64 { return atl.CallAs[float64](atl.Cached("sm.game.getTimeOfDay")) }

// [client] Sets the time of day.
//
// Parameters:
//   - t: a fraction of the day from 0 to 1, where 0.5 is noon.
func SetTimeOfDay(t float64) { atl.Cached("sm.game.setTimeOfDay").Invoke(t) }

// The game's difficulty setting.
//
// Returns: the difficulty.
func Difficulty() int { return atl.CallAs[int](atl.Cached("sm.game.getDifficulty")) }

// Game rule switches. Reading works anywhere; changing them is server-only.

// Whether creatures attack players.
//
// Returns: true if enabled.
func AggroEnabled() bool { return atl.CallAs[bool](atl.Cached("sm.game.getEnableAggro")) }

// [server] Lets creatures attack players, or stops them.
//
// Parameters:
//   - on: true to enable it.
func SetAggroEnabled(on bool) { atl.Cached("sm.game.setEnableAggro").Invoke(on) }

// Whether weapons use up ammo.
//
// Returns: true if enabled.
func AmmoConsumptionEnabled() bool {
	return atl.CallAs[bool](atl.Cached("sm.game.getEnableAmmoConsumption"))
}

// [server] Makes weapons use up ammo, or not.
//
// Parameters:
//   - on: true to enable it.
func SetAmmoConsumptionEnabled(on bool) { atl.Cached("sm.game.setEnableAmmoConsumption").Invoke(on) }

// Whether engines use up fuel.
//
// Returns: true if enabled.
func FuelConsumptionEnabled() bool {
	return atl.CallAs[bool](atl.Cached("sm.game.getEnableFuelConsumption"))
}

// [server] Makes engines use up fuel, or not.
//
// Parameters:
//   - on: true to enable it.
func SetFuelConsumptionEnabled(on bool) { atl.Cached("sm.game.setEnableFuelConsumption").Invoke(on) }

// Whether build restrictions are on.
//
// Returns: true if enabled.
func RestrictionsEnabled() bool { return atl.CallAs[bool](atl.Cached("sm.game.getEnableRestrictions")) }

// [server] Turns build restrictions on or off.
//
// Parameters:
//   - on: true to enable them.
func SetRestrictionsEnabled(on bool) { atl.Cached("sm.game.setEnableRestrictions").Invoke(on) }

// Whether parts can be upgraded.
//
// Returns: true if enabled.
func UpgradeEnabled() bool { return atl.CallAs[bool](atl.Cached("sm.game.getEnableUpgrade")) }

// [server] Allows or forbids upgrading parts.
//
// Parameters:
//   - on: true to enable it.
func SetUpgradeEnabled(on bool) { atl.Cached("sm.game.setEnableUpgrade").Invoke(on) }

// Whether crafting needs recipes.
//
// Returns: true if enabled.
func RecipesEnabled() bool { return atl.CallAs[bool](atl.Cached("sm.game.getRecipesEnabled")) }

// [server] Turns crafting recipes on or off.
//
// Parameters:
//   - on: true to enable them.
func SetRecipesEnabled(on bool) { atl.Cached("sm.game.setEnableRecipes").Invoke(on) }

// Whether the inventory has a limited number of slots.
//
// Returns: true if limited.
func LimitedInventory() bool { return atl.CallAs[bool](atl.Cached("sm.game.getLimitedInventory")) }

// [server] Turns the limited inventory on or off.
//
// Parameters:
//   - on: true to limit it.
func SetLimitedInventory(on bool) { atl.Cached("sm.game.setLimitedInventory").Invoke(on) }

// Reads a yes/no game setting by name.
//
// Parameters:
//   - name: the setting's name.
//
// Returns: its value.
func SettingBool(name string) bool {
	return atl.CallAs[bool](atl.Cached("sm.game.getSettingBoolean"), name)
}

// Reads a number game setting by name.
//
// Parameters:
//   - name: the setting's name.
//
// Returns: its value.
func SettingNumber(name string) float64 {
	return atl.CallAs[float64](atl.Cached("sm.game.getSettingValue"), name)
}

// Reads a text game setting by name.
//
// Parameters:
//   - name: the setting's name.
//
// Returns: its value.
func SettingString(name string) string {
	return atl.CallAs[string](atl.Cached("sm.game.getSettingString"), name)
}

// [server] Kicks a player out of the game.
//
// Parameters:
//   - p: the player.
func Kick(p sm.Player) { atl.Cached("sm.game.kickPlayer").Invoke(p) }

// [server] Bans a player from the game.
//
// Parameters:
//   - p: the player.
func Ban(p sm.Player) { atl.Cached("sm.game.banPlayer").Invoke(p) }

// [server] Stops the game from autosaving for a while, for example while a large change is half
// done.
//
// Parameters:
//   - reason: a name for the pause, used to resume it.
//   - ticks: the longest the pause may last.
func PauseSaving(reason string, ticks int) { atl.Cached("sm.game.pauseSaving").Invoke(reason, ticks) }

// [server] Lets the game autosave again after PauseSaving().
//
// Parameters:
//   - reason: the name the pause was given.
func ResumeSaving(reason string) { atl.Cached("sm.game.resumeSaving").Invoke(reason) }

// Leaves the game and goes back to the main menu.
func ExitToMenu() { atl.Cached("sm.game.exitToMenu").Invoke() }

// Leaves the game, plays the end credits and goes back to the main menu.
func ExitToMenuWithEndCredits() { atl.Cached("sm.game.exitToMenuWithEndCredits").Invoke() }

// [client] Reads which tutorials the player has seen, as saved with SaveWatchedTutorials().
//
// Returns: the saved table.
func LoadWatchedTutorials() atl.Value { return atl.Cached("sm.game.loadWatchedTutorials").Call() }

// [client] Saves which tutorials the player has seen.
//
// Parameters:
//   - watched: a table in a format you choose.
func SaveWatchedTutorials(watched atl.Value) {
	atl.Cached("sm.game.saveWatchedTutorials").Invoke(watched)
}
