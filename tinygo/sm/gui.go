// GUIs (sm.gui): layouts and the game's GUI interfaces. The built-in GUIs and the
// HUD, text and fade helpers are in atl/sm/gui.
// Copyright (c) 2026 The ATL Team.

package sm

import "atl"

// Bookkeeping for one GUI created by the mod: its owner script, close behaviour and bound callbacks.
type guiRecord struct {
	gui            atl.Value
	owner          int32
	destroyOnClose bool
	closeHooked    bool
	userOnClose    func()
	callbacks      []int
	released       bool
}

// Every tracked GUI.
var guiRecords []*guiRecord

// Frees a record's callbacks and, if destroyGui, destroys the GUI itself.
func releaseGuiRecord(rec *guiRecord, destroyGui bool) {
	if rec == nil || rec.released {
		return
	}
	rec.released = true
	for i, r := range guiRecords {
		if r == rec {
			guiRecords = append(guiRecords[:i], guiRecords[i+1:]...)
			break
		}
	}
	for _, id := range rec.callbacks {
		atl.UnbindCallback(id)
	}
	if destroyGui {
		rec.gui.Field("destroy").TryCall(rec.gui)
	}
	rec.gui.Free()
}

// A script's GUIs lose their callbacks when one side of it goes away, and are
// destroyed too when the script itself is destroyed.
func releaseGuisOwnedBy(self int32, destroying bool) {
	for _, rec := range append([]*guiRecord(nil), guiRecords...) {
		if rec.owner == self {
			releaseGuiRecord(rec, destroying)
		}
	}
}

// Registers the cleanup above.
var guiCleanupRegistered = atl.RegisterCleanup(releaseGuisOwnedBy)

// Options for GuiFromLayout(). Fields left empty keep the layout file's own settings.
// - `DestroyOnClose`: destroy the GUI when it closes, instead of keeping it to open again.
// - `IsHud`: show it as part of the HUD rather than as a window.
// - `IsInteractive`: let the player click it.
// - `NeedsCursor`: show the mouse cursor while it's open.
// - `HidesHotbar`: hide the hotbar while it's open.
// - `IsOverlapped`: let other GUIs open on top of it.
// - `BackgroundAlpha`: how dark the background behind it is, from 0 to 1.
type GuiOptions struct {
	DestroyOnClose  bool
	IsHud           *bool
	IsInteractive   *bool
	NeedsCursor     *bool
	HidesHotbar     *bool
	IsOverlapped    *bool
	BackgroundAlpha *float64
}

// A GUI window or HUD element (Lua's GuiInterface). Create one from a .layout file with
// GuiFromLayout(), or use one of the game's own with the atl/sm/gui functions. Button presses,
// sliders and other events call Go functions you pass to OnButton(), OnSlider() and the like.
//
// A GUI made through this type is destroyed with the script that created it, and its callbacks are
// freed with it. Client only.
type Gui struct {
	atl.Object
	rec *guiRecord
}

// Wraps a GuiInterface that came from Lua, without tracking it: it isn't destroyed with this
// script. Use AdoptGui to have it cleaned up.
//
// Parameters:
//   - v: the Lua GuiInterface.
//
// Returns: the GUI.
func NewGui(v atl.Value) Gui { return Gui{Object: atl.NewObject(v)} }

// [client] Creates a GUI from a .layout file made in the game's layout editor.
//
// Parameters:
//   - layout: the layout file's path, such as "$CONTENT_DATA/Gui/Layouts/Panel.layout".
//   - o: options such as destroyOnClose and needsCursor.
//
// Returns: the GUI, closed. Call Open() to show it.
func GuiFromLayout(layout string, o GuiOptions) Gui {
	settings := atl.Table()
	if o.IsHud != nil {
		settings.Set("isHud", *o.IsHud)
	}
	if o.IsInteractive != nil {
		settings.Set("isInteractive", *o.IsInteractive)
	}
	if o.NeedsCursor != nil {
		settings.Set("needsCursor", *o.NeedsCursor)
	}
	if o.HidesHotbar != nil {
		settings.Set("hidesHotbar", *o.HidesHotbar)
	}
	if o.IsOverlapped != nil {
		settings.Set("isOverlapped", *o.IsOverlapped)
	}
	if o.BackgroundAlpha != nil {
		settings.Set("backgroundAlpha", *o.BackgroundAlpha)
	}
	return AdoptGui(atl.Cached("sm.gui.createGuiFromLayout").Call(layout, o.DestroyOnClose, settings), o.DestroyOnClose)
}

// [client] Creates one of the game's own GUIs by the name of its sm.gui function.
//
// Parameters:
//   - factory: the function's name, such as "createContainerGui".
//   - destroyOnClose: true to destroy the GUI when it closes.
//
// Returns: the GUI, closed.
func GuiBuiltin(factory string, destroyOnClose bool) Gui {
	return AdoptGui(atl.Cached("sm.gui").Field(factory).Call(destroyOnClose), destroyOnClose)
}

// [client] Creates a GUI drawn in the world instead of on the screen, such as a marker above a
// part. Place it with SetHost() or SetWorldPosition().
//
// Parameters:
//   - width: its width, in pixels.
//   - height: its height, in pixels.
//   - layout: a layout file to fill it with. Pass nil for an empty icon.
//   - destroyOnClose: true to destroy the GUI when it closes.
//
// Returns: the GUI.
func GuiWorldIcon(width, height int, layout *string, destroyOnClose bool) Gui {
	return AdoptGui(atl.Cached("sm.gui.createWorldIconGui").Call(width, height, layout, destroyOnClose), destroyOnClose)
}

// Takes over a GuiInterface that was created somewhere else, such as by a Lua mod, so it and its
// callbacks are cleaned up with this script.
//
// Parameters:
//   - gui: the Lua GuiInterface.
//   - destroyOnClose: true to destroy the GUI when it closes.
//
// Returns: the tracked GUI.
func AdoptGui(gui atl.Value, destroyOnClose bool) Gui {
	g := Gui{Object: atl.NewObject(gui)}
	g.track(destroyOnClose)
	return g
}

// Shows the GUI.
func (g *Gui) Open() { call(g, "open") }

// Hides the GUI. A destroyOnClose GUI is destroyed.
func (g *Gui) Close() { call(g, "close") }

// Whether the GUI is open.
//
// Returns: true while it's open.
func (g *Gui) IsActive() bool { return callR[bool](g, "isActive") }

// Destroys the GUI now and frees its callbacks.
func (g *Gui) Destroy() {
	if g.rec != nil {
		releaseGuiRecord(g.rec, true)
	} else {
		call(g, "destroy")
	}
	g.rec = nil
}

// Sets a widget's text.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - text: the text. "#{TAG}" localization tags are translated.
func (g *Gui) SetText(widget, text string) { call(g, "setText", widget, text) }

// Shows or hides a widget.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - visible: true to show it.
func (g *Gui) SetVisible(widget string, visible bool) { call(g, "setVisible", widget, visible) }

// Sets the image an image widget shows.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - imagePath: the image file's path.
func (g *Gui) SetImage(widget, imagePath string) { call(g, "setImage", widget, imagePath) }

// Sets a widget's color.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - c: the widget's new color.
func (g *Gui) SetColor(widget string, c Color) { call(g, "setColor", widget, c) }

// Shows an item's inventory icon in a widget.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - item: the item's uuid.
func (g *Gui) SetIconImage(widget string, item Uuid) { call(g, "setIconImage", widget, item) }

// Shows a turning 3D preview of an item in a widget.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - item: the item's uuid.
func (g *Gui) SetMeshPreview(widget string, item Uuid) { call(g, "setMeshPreview", widget, item) }

// Shows a button as pressed or not, for toggle buttons.
//
// Parameters:
//   - widget: the button's name in the layout.
//   - pressed: true to show it pressed.
func (g *Gui) SetButtonState(widget string, pressed bool) { call(g, "setButtonState", widget, pressed) }

// Enables or disables a button. A disabled button is greyed out and can't be clicked.
//
// Parameters:
//   - widget: the button's name in the layout.
//   - enabled: true to enable it.
func (g *Gui) SetButtonEnabled(widget string, enabled bool) {
	call(g, "setButtonEnabled", widget, enabled)
}

// Sets a widget's visual state, as defined in its layout.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - state: the state's number.
func (g *Gui) SetWidgetState(widget string, state int) { call(g, "setWidgetState", widget, state) }

// Gives a widget keyboard focus, for example so the player can type in an edit box straight away.
//
// Parameters:
//   - widget: the widget's name in the layout.
func (g *Gui) SetFocus(widget string) { call(g, "setFocus", widget) }

// Passes data to a widget that displays it, such as a built-in GUI's custom widget.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - data: the data, in the format the widget expects.
func (g *Gui) SetData(widget string, data atl.Value) { call(g, "setData", widget, data) }

// Sets a slider's number of steps and its position.
//
// Parameters:
//   - slider: the slider's name in the layout.
//   - rng: the number of steps.
//   - position: the step it's at, from 0 to range - 1.
func (g *Gui) SetSliderData(slider string, rng, position int) {
	call(g, "setSliderData", slider, rng, position)
}

// Moves a slider.
//
// Parameters:
//   - slider: the slider's name in the layout.
//   - position: the step to move to.
func (g *Gui) SetSliderPosition(slider string, position int) {
	call(g, "setSliderPosition", slider, position)
}

// Sets a slider's number of steps.
//
// Parameters:
//   - slider: the slider's name in the layout.
//   - rng: the number of steps.
func (g *Gui) SetSliderRange(slider string, rng int) { call(g, "setSliderRange", slider, rng) }

// Shows a container's items in a grid widget, which the player can then move items in and out of.
//
// Parameters:
//   - grid: the grid's name in the layout.
//   - c: the container to show; the grid gets one cell per slot.
func (g *Gui) SetContainer(grid string, c Container) { call(g, "setContainer", grid, c) }

// Sets how many cells a grid has.
//
// Parameters:
//   - grid: the grid's name in the layout.
//   - size: the number of cells.
func (g *Gui) SetGridSize(grid string, size int) { call(g, "setGridSize", grid, size) }

// Adds an item to the end of a grid.
//
// Parameters:
//   - grid: the grid's name in the layout.
//   - item: the item's data table.
func (g *Gui) AddGridItem(grid string, item atl.Value) { call(g, "addGridItem", grid, item) }

// Replaces one item of a grid.
//
// Parameters:
//   - grid: the grid's name in the layout.
//   - index: the item's position in the grid.
//   - item: the new item data table.
func (g *Gui) SetGridItem(grid string, index int, item atl.Value) {
	call(g, "setGridItem", grid, index, item)
}

// Removes every item from a grid.
//
// Parameters:
//   - grid: the grid's name in the layout.
func (g *Gui) ClearGrid(grid string) { call(g, "clearGrid", grid) }

// Adds an entry to a list widget.
//
// Parameters:
//   - list: the list's name in the layout.
//   - item: the entry's text, which also names it.
//   - data: any value to keep with the entry. Pass nil for none.
func (g *Gui) AddListItem(list, item string, data atl.Value) {
	call(g, "addListItem", list, item, data)
}

// Removes every entry from a list widget.
//
// Parameters:
//   - list: the list's name in the layout.
func (g *Gui) ClearList(list string) { call(g, "clearList", list) }

// Selects an entry of a list widget.
//
// Parameters:
//   - list: the list's name in the layout.
//   - item: the entry's name.
func (g *Gui) SetSelectedListItem(list, item string) { call(g, "setSelectedListItem", list, item) }

// Plays an effect defined on a widget, such as a flash or a sound.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - effect: the effect's name.
//   - restart: true to start it over if it's already playing.
func (g *Gui) PlayEffect(widget, effect string, restart bool) {
	call(g, "playEffect", widget, effect, restart)
}

// Stops an effect on a widget.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - effect: the effect's name.
//   - immediate: true to cut it off at once instead of letting it finish.
func (g *Gui) StopEffect(widget, effect string, immediate bool) {
	call(g, "stopEffect", widget, effect, immediate)
}

// For world GUIs: attaches the GUI to an object so it follows it.
//
// Parameters:
//   - host: the shape, character or other object to follow.
//   - bone: a bone of the host to follow, for animated characters. Pass "" to follow the
//     host itself.
func (g *Gui) SetHost(host atl.Wrapper, bone string) {
	if bone == "" {
		call(g, "setHost", host)
	} else {
		call(g, "setHost", host, bone)
	}
}

// For world GUIs: places the GUI at a point in the world.
//
// Parameters:
//   - p: the point to show the GUI at, in world space.
func (g *Gui) SetWorldPosition(p Vec3) { call(g, "setWorldPosition", p) }

// For world GUIs: where the GUI is in the world.
//
// Returns: the position.
func (g *Gui) WorldPosition() Vec3 { return callR[Vec3](g, "getWorldPosition") }

// For world GUIs: hides the GUI when something blocks the view of it.
//
// Parameters:
//   - required: true to hide it when blocked.
func (g *Gui) SetRequireLineOfSight(required bool) { call(g, "setRequireLineOfSight", required) }

// For world GUIs: how far away the GUI is still drawn.
//
// Parameters:
//   - d: the distance, in meters.
func (g *Gui) SetMaxRenderDistance(d float64) { call(g, "setMaxRenderDistance", d) }

// For world GUIs: over how much distance the GUI fades out near its maximum distance.
//
// Parameters:
//   - rng: the distance, in meters.
func (g *Gui) SetFadeRange(rng float64) { call(g, "setFadeRange", rng) }

// Sets the effects played when the GUI opens and closes.
//
// Parameters:
//   - openEffect: the effect played on open.
//   - closeEffect: the effect played on close.
func (g *Gui) SetOpenCloseEffect(openEffect, closeEffect string) {
	call(g, "setOpenCloseEffect", openEffect, closeEffect)
}

// Selects an option of a drop-down.
//
// Parameters:
//   - dropDown: the drop-down's name in the layout.
//   - item: the option to select.
func (g *Gui) SetSelectedDropDownItem(dropDown, item string) {
	call(g, "setSelectedDropDownItem", dropDown, item)
}

// Limits how far a slider can be moved, without changing its number of steps.
//
// Parameters:
//   - slider: the slider's name in the layout.
//   - limit: the highest step it can reach.
func (g *Gui) SetSliderRangeLimit(slider string, limit int) {
	call(g, "setSliderRangeLimit", slider, limit)
}

// Shows an item icon from an icon atlas. Get the three names from gui.ItemIcon().
//
// Parameters:
//   - imageBox: the image widget's name in the layout.
//   - resource: the icon atlas.
//   - group: the icon's group in the atlas.
//   - name: the icon's name.
func (g *Gui) SetItemIcon(imageBox, resource, group, name string) {
	call(g, "setItemIcon", imageBox, resource, group, name)
}

// Describes a grid for CreateGrid(): the kind of grid, the layout of each item, the item size in
// pixels, and how many items it holds.
type GridSpec struct {
	Type                             string
	Layout                           string
	ItemWidth, ItemHeight, ItemCount int
}

// Creates a grid of items inside a widget.
//
// Parameters:
//   - grid: the widget's name in the layout.
//   - spec: the grid's type, item layout, item size and item count.
func (g *Gui) CreateGrid(grid string, spec GridSpec) {
	t := atl.Table().Set("type", spec.Type).Set("layout", spec.Layout).Set("itemWidth", spec.ItemWidth)
	t.Set("itemHeight", spec.ItemHeight).Set("itemCount", spec.ItemCount)
	call(g, "createGridFromJson", grid, t)
}

// Adds the items listed in a JSON file to a grid.
//
// Parameters:
//   - grid: the grid's name in the layout.
//   - jsonPath: the JSON file's path.
//   - additionalData: extra data added to every item. Pass nil for none.
func (g *Gui) AddGridItemsFromFile(grid, jsonPath string, additionalData atl.Value) {
	call(g, "addGridItemsFromFile", grid, jsonPath, additionalData)
}

// Shows the items of several containers in one grid.
//
// Parameters:
//   - grid: the grid's name in the layout.
//   - containers: the containers, in order.
func (g *Gui) SetContainers(grid string, containers []Container) {
	call(g, "setContainers", grid, atl.List(containers))
}

// Plays an effect on one item of a grid.
//
// Parameters:
//   - grid: the grid's name in the layout.
//   - index: the item's position.
//   - effect: the effect's name.
//   - restart: true to start it over if it's already playing.
func (g *Gui) PlayGridEffect(grid string, index int, effect string, restart bool) {
	call(g, "playGridEffect", grid, index, effect, restart)
}

// Stops an effect on one item of a grid.
//
// Parameters:
//   - grid: the grid's name in the layout.
//   - index: the item's position.
//   - effect: the effect's name.
func (g *Gui) StopGridEffect(grid string, index int, effect string) {
	call(g, "stopGridEffect", grid, index, effect)
}

// For the Survival HUD: shows that the player picked up items.
//
// Parameters:
//   - item: the item's uuid.
//   - amount: how many.
func (g *Gui) AddToPickupDisplay(item Uuid, amount int) { call(g, "addToPickupDisplay", item, amount) }

// For the Survival HUD: shows that items left the player's inventory.
//
// Parameters:
//   - item: the item's uuid.
//   - amount: how many.
func (g *Gui) RemoveFromPickupDisplay(item Uuid, amount int) {
	call(g, "removeFromPickupDisplay", item, amount)
}

// For the compass HUD: adds an icon to the compass.
//
// Parameters:
//   - icon: a name for the icon, used by the other compass functions.
//   - image: the icon's image. Pass nil for the default.
//   - showDistance: true to show the distance to it.
//   - width: the icon's width, in pixels. Pass nil for the default.
//   - height: the icon's height, in pixels. Pass nil for the default.
func (g *Gui) CompassAddIcon(icon string, image *string, showDistance bool, width, height *int) {
	call(g, "compassAddIcon", icon, image, showDistance, width, height)
}

// For the compass HUD: removes an icon.
//
// Parameters:
//   - icon: the icon's name.
func (g *Gui) CompassRemoveIcon(icon string) { call(g, "compassRemoveIcon", icon) }

// For the compass HUD: points an icon at a place in the world.
//
// Parameters:
//   - icon: the icon's name.
//   - position: the place to point at.
//   - world: the place's world. Pass World{} for the current world.
func (g *Gui) CompassSetIconWorldPosition(icon string, position Vec3, world World) {
	call(g, "compassSetIconWorldPosition", icon, position, world)
}

// For the compass HUD: makes an icon point at an object as it moves.
//
// Parameters:
//   - icon: the icon's name.
//   - host: the object to point at.
//   - joint: a joint or bone of the host to point at. Pass "" for the host itself.
func (g *Gui) CompassSetIconHost(icon string, host atl.Wrapper, joint string) {
	if joint == "" {
		call(g, "compassSetIconHost", icon, host)
	} else {
		call(g, "compassSetIconHost", icon, host, joint)
	}
}

// For the compass HUD: whether an icon merges with icons close to it.
//
// Parameters:
//   - icon: the icon's name.
//   - stacking: true to let it merge.
func (g *Gui) CompassSetIconStacking(icon string, stacking bool) {
	call(g, "compassSetIconStacking", icon, stacking)
}

// For the compass HUD: plays a ping effect on an icon to draw attention to it.
//
// Parameters:
//   - icon: the icon's name.
//   - effect: the effect's name.
//   - color: the ping's color. Pass nil for the default.
func (g *Gui) CompassPingMarker(icon, effect string, color *Color) {
	call(g, "compassPingMarker", icon, effect, color)
}

// One task of a quest for TrackQuest(): its text, how many of it are done (`Count`) out of how
// many (`Target`), and whether it's complete.
type QuestTask struct {
	Name     string
	Text     string
	Count    int
	Target   int
	Complete bool
}

// For the quest tracker HUD: shows a quest and its tasks.
//
// Parameters:
//   - name: a name for the quest, used to update or remove it.
//   - title: the quest's title.
//   - mainQuest: true to show it as a main quest.
//   - tasks: the quest's tasks.
//   - icon: the quest's icon. Pass nil for the default.
func (g *Gui) TrackQuest(name, title string, mainQuest bool, tasks []QuestTask, icon *string) {
	list := atl.Table()
	for _, t := range tasks {
		list.Append(atl.Table().Set("name", t.Name).Set("text", t.Text).Set("count", t.Count).
			Set("target", t.Target).Set("complete", t.Complete))
	}
	call(g, "trackQuest", name, title, mainQuest, list, icon)
}

// For the quest tracker HUD: removes a quest.
//
// Parameters:
//   - name: the quest's name.
func (g *Gui) UntrackQuest(name string) { call(g, "untrackQuest", name) }

// Runs a function when a button is clicked.
//
// Parameters:
//   - button: the button's name in the layout.
//   - fn: called on each click.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnButton(button string, fn func()) *Gui {
	return g.bind("setButtonCallback", button, func(atl.Value) { fn() })
}

// Runs a function whenever the text in an edit box changes.
//
// Parameters:
//   - editBox: the edit box's name in the layout.
//   - fn: called with the new text.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnTextChanged(editBox string, fn func(text string)) *Gui {
	return g.bind("setTextChangedCallback", editBox, func(a atl.Value) { fn(a.Index(2).String()) })
}

// Runs a function when the player presses Enter in an edit box.
//
// Parameters:
//   - editBox: the edit box's name in the layout.
//   - fn: called with the text.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnTextAccepted(editBox string, fn func(text string)) *Gui {
	return g.bind("setTextAcceptedCallback", editBox, func(a atl.Value) { fn(a.Index(2).String()) })
}

// Runs a function when a slider moves.
//
// Parameters:
//   - slider: the slider's name in the layout.
//   - fn: called with the new position.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnSlider(slider string, fn func(position int)) *Gui {
	return g.bind("setSliderCallback", slider, func(a atl.Value) { fn(int(a.Index(2).ToNumber())) })
}

// Turns a widget into a horizontal slider.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - rng: the number of steps.
//   - value: the starting step.
//   - fn: called with the new position when it moves.
//   - numbered: true to show step numbers.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) HorizontalSlider(widget string, rng, value int, fn func(position int), numbered bool) *Gui {
	name := g.bindHandler(func(a atl.Value) { fn(int(a.Index(1).ToNumber())) })
	call(g, "createHorizontalSlider", widget, rng, value, name, numbered)
	return g
}

// Turns a widget into a vertical slider.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - rng: the number of steps.
//   - value: the starting step.
//   - fn: called with the new position when it moves.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) VerticalSlider(widget string, rng, value int, fn func(position int)) *Gui {
	name := g.bindHandler(func(a atl.Value) { fn(int(a.Index(1).ToNumber())) })
	call(g, "createVerticalSlider", widget, rng, value, name)
	return g
}

// Turns a widget into a drop-down list of options.
//
// Parameters:
//   - widget: the widget's name in the layout.
//   - options: the options, in order.
//   - fn: called with the option the player picks.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) DropDown(widget string, options []string, fn func(option string)) *Gui {
	name := g.bindHandler(func(a atl.Value) { fn(a.Index(1).String()) })
	call(g, "createDropDown", widget, name, options)
	return g
}

// Runs a function when a button inside a grid item is clicked.
//
// Parameters:
//   - button: the button's name in the grid item's layout.
//   - fn: called with the item's position and data.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnGridButton(button string, fn func(index int, item atl.Value)) *Gui {
	return g.bind("setGridButtonCallback", button, func(a atl.Value) { fn(int(a.Index(2).ToNumber()), a.Index(3)) })
}

// Runs a function when a grid item is clicked.
//
// Parameters:
//   - grid: the grid's name in the layout.
//   - fn: called with the item's position and data.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnGridItemClicked(grid string, fn func(index int, item atl.Value)) *Gui {
	return g.bind("setGridItemClickedCallback", grid, func(a atl.Value) { fn(int(a.Index(2).ToNumber()), a.Index(3)) })
}

// Runs a function when an entry of a list widget is selected.
//
// Parameters:
//   - list: the list's name in the layout.
//   - fn: called with the game's arguments, including the selected entry.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnListSelection(list string, fn func(args atl.Value)) *Gui {
	return g.bind("setListSelectionCallback", list, fn)
}

// Runs a function when the GUI opens.
//
// Parameters:
//   - fn: called on each open.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnOpen(fn func()) *Gui {
	name := g.bindHandler(func(atl.Value) { fn() })
	call(g, "setOnOpenCallback", name)
	return g
}

// Runs a function when the GUI closes.
//
// Parameters:
//   - fn: called on each close.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnClose(fn func()) *Gui {
	g.record().userOnClose = fn
	g.hookClose()
	return g
}

// Removes the function OnClose() set. A destroyOnClose GUI is still destroyed when it closes.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) ClearOnClose() *Gui {
	rec := g.record()
	rec.userOnClose = nil
	if !rec.destroyOnClose && rec.closeHooked {
		call(g, "clearOnCloseCallback")
		rec.closeHooked = false
	}
	return g
}

// Runs a function when an item of a grid changes, for example when the player moves an item.
//
// Parameters:
//   - grid: the grid's name in the layout.
//   - fn: called with the game's arguments: the grid, the item's position and the item.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnGridItemChanged(grid string, fn func(args atl.Value)) *Gui {
	return g.bind("setGridItemChangedCallback", grid, fn)
}

// Runs a function when the mouse moves onto or off a grid item.
//
// Parameters:
//   - button: the grid item's name in the layout.
//   - fn: called with the game's arguments.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnGridMouseFocus(button string, fn func(args atl.Value)) *Gui {
	return g.bind("setGridMouseFocusCallback", button, fn)
}

// For the dress bot GUI: runs a function when the player unlocks a clothing item.
//
// Parameters:
//   - fn: called with the unlocked item's uuid.
//
// Returns: this GUI, so calls can be chained.
func (g *Gui) OnDressbotUnlock(fn func(item Uuid)) *Gui {
	name := g.bindHandler(func(a atl.Value) { fn(atl.As[Uuid](a.Index(1))) })
	call(g, "setDressbotUnlockCallback", name)
	return g
}

// This GUI's record, creating it if needed.
func (g *Gui) record() *guiRecord {
	if g.rec == nil {
		g.track(false)
	}
	return g.rec
}

// Registers the GUI so it's cleaned up with the current script.
func (g *Gui) track(destroyOnClose bool) {
	v := g.Value().Keep()
	g.Object = atl.NewObject(v)
	g.rec = &guiRecord{gui: v, owner: atl.CurrentSelf(), destroyOnClose: destroyOnClose}
	guiRecords = append(guiRecords, g.rec)
	if destroyOnClose && !v.IsNil() {
		g.hookClose()
	}
}

// Installs the internal on-close handler (user callback and destroyOnClose cleanup).
func (g *Gui) hookClose() {
	rec := g.record()
	if rec.closeHooked {
		return
	}
	rec.closeHooked = true
	name := g.bindHandler(func(atl.Value) {
		if rec.released {
			return
		}
		if rec.userOnClose != nil {
			rec.userOnClose()
		}
		if rec.destroyOnClose {
			releaseGuiRecord(rec, false)
		}
	})
	call(g, "setOnCloseCallback", name)
}

// Binds a callback owned by this GUI and returns its Lua method name.
func (g *Gui) bindHandler(fn func(args atl.Value)) string {
	rec := g.record()
	name, id := atl.BindCallback(func(a atl.Value) atl.Value {
		fn(a)
		return atl.Value{}
	})
	rec.callbacks = append(rec.callbacks, id)
	return name
}

// Binds a callback and passes its name to a GuiInterface setter.
func (g *Gui) bind(setter, widget string, fn func(args atl.Value)) *Gui {
	name := g.bindHandler(fn)
	call(g, setter, widget, name)
	return g
}
