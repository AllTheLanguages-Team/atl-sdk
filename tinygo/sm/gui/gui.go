// GUI helpers (sm.gui): chat, alerts, interaction text, the game's built-in GUIs, and HUD,
// text and fade helpers. GUIs themselves are sm.Gui.
// Copyright (c) 2026 The ATL Team.

package gui

import (
	"atl"
	"atl/sm"
)

// Writes a message in the chat. Color tags such as "#ff0000" color the text after them.
//
// Parameters:
//   - message: the message.
func Chat(message string) { atl.Cached("sm.gui.chatMessage").Invoke(message) }

// Shows large text in the middle of the screen.
//
// Parameters:
//   - text: the text.
//   - seconds: how long it stays.
//   - queued: true to wait until other alerts have finished.
func Alert(text string, seconds float64, queued bool) {
	atl.Cached("sm.gui.displayAlertText").Invoke(text, seconds, queued)
}

// The key bound to an input action, formatted for interaction text.
//
// Parameters:
//   - action: the action, such as "Use" or "Tinker".
//   - colored: true to color the key's name.
//
// Returns: the key's name, such as "E".
func KeyBinding(action string, colored bool) string {
	return atl.CallAs[string](atl.Cached("sm.gui.getKeyBinding"), action, colored)
}

// Sets the interaction text shown when looking at something: `gui.Interaction("Use", "Toggle")`
// shows "[E] Toggle". Call it from ClientCanInteract().
//
// Parameters:
//   - action: the input action whose key to show.
//   - label: what pressing it does.
func Interaction(action, label string) {
	atl.Cached("sm.gui.setInteractionText").Invoke("", KeyBinding(action, true), label)
}

// Sets the interaction text from raw parts, alternating text and key bindings.
//
// Parameters:
//   - text1: the first text.
//   - binding1: the first key binding. Pass "" for none.
//   - text2: the second text.
//   - binding2: the second key binding.
//   - text3: the third text.
func SetInteractionText(text1, binding1, text2, binding2, text3 string) {
	atl.Cached("sm.gui.setInteractionText").Invoke(text1, binding1, text2, binding2, text3)
}

func create(factory string, destroyOnClose bool) sm.Gui {
	return sm.AdoptGui(atl.Cached("sm.gui."+factory).Call(destroyOnClose), destroyOnClose)
}

// [client] Creates the game's ammunition container GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateAmmunitionContainerGui(destroyOnClose bool) sm.Gui {
	return create("createAmmunitionContainerGui", destroyOnClose)
}

// [client] Creates the game's battery container GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateBatteryContainerGui(destroyOnClose bool) sm.Gui {
	return create("createBatteryContainerGui", destroyOnClose)
}

// [client] Creates the game's challenge mode HUD GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateChallengeHUDGui(destroyOnClose bool) sm.Gui {
	return create("createChallengeHUDGui", destroyOnClose)
}

// [client] Creates the game's challenge message GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateChallengeMessageGui(destroyOnClose bool) sm.Gui {
	return create("createChallengeMessageGui", destroyOnClose)
}

// [client] Creates the game's character customization GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateCharacterCustomizationGui(destroyOnClose bool) sm.Gui {
	return create("createCharacterCustomizationGui", destroyOnClose)
}

// [client] Creates the game's chemical container GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateChemicalContainerGui(destroyOnClose bool) sm.Gui {
	return create("createChemicalContainerGui", destroyOnClose)
}

// [client] Creates the game's compass HUD GUI. Like every Gui, it's destroyed with the script that
// created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateCompassHudGui(destroyOnClose bool) sm.Gui {
	return create("createCompassHudGui", destroyOnClose)
}

// [client] Creates the game's container GUI. Like every Gui, it's destroyed with the script that
// created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateContainerGui(destroyOnClose bool) sm.Gui {
	return create("createContainerGui", destroyOnClose)
}

// [client] Creates the game's craftbot GUI. Like every Gui, it's destroyed with the script that
// created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateCraftBotGui(destroyOnClose bool) sm.Gui {
	return create("createCraftBotGui", destroyOnClose)
}

// [client] Creates the game's dress bot (outfit) GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateDressBotGui(destroyOnClose bool) sm.Gui {
	return create("createDressBotGui", destroyOnClose)
}

// [client] Creates the game's engine GUI. Like every Gui, it's destroyed with the script that
// created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateEngineGui(destroyOnClose bool) sm.Gui { return create("createEngineGui", destroyOnClose) }

// [client] Creates the game's fertilizer container GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateFertilizerContainerGui(destroyOnClose bool) sm.Gui {
	return create("createFertilizerContainerGui", destroyOnClose)
}

// [client] Creates the game's gas container GUI. Like every Gui, it's destroyed with the script
// that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateGasContainerGui(destroyOnClose bool) sm.Gui {
	return create("createGasContainerGui", destroyOnClose)
}

// [client] Creates the game's glowstick container GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateGlowstickContainerGui(destroyOnClose bool) sm.Gui {
	return create("createGlowstickContainerGui", destroyOnClose)
}

// [client] Creates the game's hideout GUI. Like every Gui, it's destroyed with the script that
// created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateHideoutGui(destroyOnClose bool) sm.Gui { return create("createHideoutGui", destroyOnClose) }

// [client] Creates the game's logbook GUI. Like every Gui, it's destroyed with the script that
// created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateLogbookGui(destroyOnClose bool) sm.Gui { return create("createLogbookGui", destroyOnClose) }

// [client] Creates the game's mechanic station GUI. Like every Gui, it's destroyed with the script
// that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateMechanicStationGui(destroyOnClose bool) sm.Gui {
	return create("createMechanicStationGui", destroyOnClose)
}

// [client] Creates the game's mining hub dispenser GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateMininghubDispenserGui(destroyOnClose bool) sm.Gui {
	return create("createMininghubDispenserGui", destroyOnClose)
}

// [client] Creates the game's name tag GUI. Like every Gui, it's destroyed with the script that
// created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateNameTagGui(destroyOnClose bool) sm.Gui { return create("createNameTagGui", destroyOnClose) }

// [client] Creates the game's ore crusher container GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateOreCrusherContainerGui(destroyOnClose bool) sm.Gui {
	return create("createOreCrusherContainerGui", destroyOnClose)
}

// [client] Creates the game's portable crafter GUI. Like every Gui, it's destroyed with the script
// that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreatePortableCrafterGui(destroyOnClose bool) sm.Gui {
	return create("createPortableCrafterGui", destroyOnClose)
}

// [client] Creates the game's prospector container GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateProspectorContainerGui(destroyOnClose bool) sm.Gui {
	return create("createProspectorContainerGui", destroyOnClose)
}

// [client] Creates the game's quest tracker GUI. Like every Gui, it's destroyed with the script
// that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateQuestTrackerGui(destroyOnClose bool) sm.Gui {
	return create("createQuestTrackerGui", destroyOnClose)
}

// [client] Creates the game's refinery container GUI. Like every Gui, it's destroyed with the
// script that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateRefineryContainerGui(destroyOnClose bool) sm.Gui {
	return create("createRefineryContainerGui", destroyOnClose)
}

// [client] Creates the game's sawbot GUI. Like every Gui, it's destroyed with the script that
// created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateSawbotGui(destroyOnClose bool) sm.Gui { return create("createSawbotGui", destroyOnClose) }

// [client] Creates the game's seat GUI. Like every Gui, it's destroyed with the script that
// created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateSeatGui(destroyOnClose bool) sm.Gui { return create("createSeatGui", destroyOnClose) }

// [client] Creates the game's seat upgrade GUI. Like every Gui, it's destroyed with the script
// that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateSeatUpgradeGui(destroyOnClose bool) sm.Gui {
	return create("createSeatUpgradeGui", destroyOnClose)
}

// [client] Creates the game's seed container GUI. Like every Gui, it's destroyed with the script
// that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateSeedContainerGui(destroyOnClose bool) sm.Gui {
	return create("createSeedContainerGui", destroyOnClose)
}

// [client] Creates the game's steering bearing GUI. Like every Gui, it's destroyed with the script
// that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateSteeringBearingGui(destroyOnClose bool) sm.Gui {
	return create("createSteeringBearingGui", destroyOnClose)
}

// [client] Creates the game's Survival HUD GUI. Like every Gui, it's destroyed with the script
// that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateSurvivalHudGui(destroyOnClose bool) sm.Gui {
	return create("createSurvivalHudGui", destroyOnClose)
}

// [client] Creates the game's water container GUI. Like every Gui, it's destroyed with the script
// that created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateWaterContainerGui(destroyOnClose bool) sm.Gui {
	return create("createWaterContainerGui", destroyOnClose)
}

// [client] Creates the game's workbench GUI. Like every Gui, it's destroyed with the script that
// created it.
//
// Parameters:
//   - destroyOnClose: true to destroy the GUI when it closes; false keeps it for opening again.
//
// Returns: the GUI, closed. Call Open() to show it.
func CreateWorkbenchGui(destroyOnClose bool) sm.Gui {
	return create("createWorkbenchGui", destroyOnClose)
}

// [client] A size, in pixels or in 720p GUI units depending on the function.
type Size struct {
	Width, Height float64
}

// [client] The size of the game window.
//
// Returns: the width and height, in pixels.
func ScreenSize() Size {
	r := atl.Cached("sm.gui.getScreenSize").CallAll()
	return Size{sm.At[float64](r, 0), sm.At[float64](r, 1)}
}

// [client] How much space some text takes up when drawn.
//
// Parameters:
//   - text: the text to measure, with any color tags in it.
//   - font: the font's name.
//   - align: the text's alignment, such as "Left" or "Center".
//   - maxWidth: wrap the text at this width. Pass nil for no wrapping.
//   - replaceTags: true to translate "#{TAG}" localization tags first.
//
// Returns: the size, in 720p GUI units.
func ComputeTextSize(text, font, align string, maxWidth *float64, replaceTags bool) Size {
	r := atl.Cached("sm.gui.computeTextSize").CallAll(text, font, align, maxWidth, replaceTags)
	return Size{sm.At[float64](r, 0), sm.At[float64](r, 1)}
}

// [client] The language the game is set to.
//
// Returns: the language's name, such as "English".
func CurrentLanguage() string { return atl.CallAs[string](atl.Cached("sm.gui.getCurrentLanguage")) }

// [client] Replaces "#{TAG}" localization tags in text with the current language's words.
//
// Parameters:
//   - text: the text with tags.
//
// Returns: the translated text.
func Translate(text string) string {
	return atl.CallAs[string](atl.Cached("sm.gui.translateLocalizationTags"), text)
}

// Turns a number of game ticks into a clock time.
//
// Parameters:
//   - ticks: the number of ticks (40 per second).
//
// Returns: the time as "HH:MM:SS".
func TicksToTimeString(ticks int) string {
	return atl.CallAs[string](atl.Cached("sm.gui.ticksToTimeString"), ticks)
}

// Where an item's icon is: its atlas (`Resource`), group and name, for Gui.SetItemIcon().
type ItemIcon struct {
	Resource, Group, Name string
}

// Looks up where an item's icon is.
//
// Parameters:
//   - item: the item's uuid.
//
// Returns: the icon's atlas, group and name, or empty fields if the item has no icon.
func ItemIconOf(item sm.Uuid) ItemIcon {
	t := atl.Cached("sm.gui.getItemIconFromUuid").Call(item)
	if t.IsNil() {
		return ItemIcon{}
	}
	return ItemIcon{atl.FieldAs[string](t, "itemResource"), atl.FieldAs[string](t, "group"),
		atl.FieldAs[string](t, "name")}
}

// [client] Whether any GUI is open.
//
// Returns: true while a GUI is open.
func HasActiveGui() bool { return atl.CallAs[bool](atl.Cached("sm.gui.hasActiveGui")) }

// [client] Hides or shows the whole HUD.
//
// Parameters:
//   - hide: true to hide it.
func HideGui(hide bool) { atl.Cached("sm.gui.hideGui").Invoke(hide) }

// [client] Hides or shows the hotbar.
//
// Parameters:
//   - hide: true to hide it.
func HideHotbar(hide bool) { atl.Cached("sm.gui.hideHotbar").Invoke(hide) }

// [client] Stops the player from opening the pause menu, for example during a cutscene.
//
// Parameters:
//   - block: true to block it.
func BlockInGameMenu(block bool) { atl.Cached("sm.gui.blockInGameMenu").Invoke(block) }

// [client] Fills the circle around the crosshair, as when holding the interact key on something.
//
// Parameters:
//   - fraction: how full it is, from 0 to 1.
func SetProgressFraction(fraction float64) { atl.Cached("sm.gui.setProgressFraction").Invoke(fraction) }

// [client] Shows text above a character's head. Only visible in dev mode.
//
// Parameters:
//   - c: the character.
//   - text: the text to show above the head.
//   - clear: true to replace the text already shown, false to add to it.
func SetCharacterDebugText(c sm.Character, text string, clear bool) {
	atl.Cached("sm.gui.setCharacterDebugText").Invoke(c, text, clear)
}

// [client] Runs a function when the game shows a notification popup.
//
// Parameters:
//   - fn: called with the game's arguments for the message.
func OnDisplayMessage(fn func(args atl.Value)) {
	atl.Cached("sm.gui.bindDisplayMessageCallback").Invoke(sm.BindCallback(fn))
}

// [client] Fades the screen to black.
//
// Parameters:
//   - duration: how long the fade takes, in seconds.
//   - timeout: how long it stays black before fading back by itself, in seconds.
func StartFadeToBlack(duration, timeout float64) {
	atl.Cached("sm.gui.startFadeToBlack").Invoke(duration, timeout)
}

// [client] Fades to black, waits until the world around the player has loaded, then fades back in.
//
// Parameters:
//   - duration: how long each fade takes, in seconds.
//   - timeout: the longest it waits, in seconds.
func StartFadeToBlackWaitForWorld(duration, timeout float64) {
	atl.Cached("sm.gui.startFadeToBlackWaitForWorld").Invoke(duration, timeout)
}

// [client] Fades the screen back in from black.
//
// Parameters:
//   - duration: how long the fade takes, in seconds.
//   - force: true to fade back even if the game is still loading.
func EndFadeToBlack(duration float64, force bool) {
	atl.Cached("sm.gui.endFadeToBlack").Invoke(duration, force)
}

// [client] Leaves the game and goes back to the main menu.
func ExitToMenu() { atl.Cached("sm.gui.exitToMenu").Invoke() }

// [client] Opens the garage's menu for importing a creation.
func OpenGarageImportGui() { atl.Cached("sm.gui.openGarageImportGui").Invoke() }

// [client] Sets the container the garage import menu takes materials from.
//
// Parameters:
//   - c: the container to take materials from, such as the player's inventory or a chest.
func SetGarageImportGuiStorage(c sm.Container) {
	atl.Cached("sm.gui.setGarageImportGuiStorage").Invoke(c)
}

// [client] Runs a function when a button in the garage import menu is pressed.
//
// Parameters:
//   - fn: called with the game's arguments.
func OnGarageButton(fn func(args atl.Value)) {
	atl.Cached("sm.gui.setGarageButtonCallback").Invoke(sm.BindCallback(fn))
}

// [client] Runs a function when importing a creation in the garage fails.
//
// Parameters:
//   - fn: called with the game's arguments, including the error.
func OnGarageError(fn func(args atl.Value)) {
	atl.Cached("sm.gui.setGarageErrorCallback").Invoke(sm.BindCallback(fn))
}
