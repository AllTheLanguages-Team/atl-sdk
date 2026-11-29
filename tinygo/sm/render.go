// Rendering and visual object types: blueprint visualizations, cull sphere groups,
// builder guides and JsonGuis. The sm.* namespaces that create them are the atl/sm/... packages.
// Copyright (c) 2026 The ATL Team.

package sm

import "atl"

// [client] A see-through ghost of a blueprint, shown in the world without being built. Create one
// with visualization.CreateBlueprint() or visualization.CreateBuilderGuide().
type BlueprintVisualization struct{ atl.Object }

// Moves the ghost.
//
// Parameters:
//   - p: the new position, in world space.
func (b BlueprintVisualization) SetPosition(p Vec3) { call(b, "setPosition", p) }

// Rotates the ghost.
//
// Parameters:
//   - q: the new rotation.
func (b BlueprintVisualization) SetRotation(q Quat) { call(b, "setRotation", q) }

// Scales the ghost.
//
// Parameters:
//   - s: the scale along x, y and z; 1 is normal size.
func (b BlueprintVisualization) SetScale(s Vec3) { call(b, "setScale", s) }

// Sets how the ghost is drawn.
//
// Parameters:
//   - color: the style's name, such as "valid" or "invalid".
func (b BlueprintVisualization) SetVisualizationColor(color string) {
	call(b, "setVisualizationColor", color)
}

// Rechecks a builder guide ghost against the creation. Call it when the creation changes.
func (b BlueprintVisualization) UpdateBuilderGuide() { call(b, "updateBuilderGuide") }

// Removes the ghost.
func (b BlueprintVisualization) Destroy() { call(b, "destroy") }

// Keeps track of which of many spheres are near a moving point, for example to load and unload
// things around the player cheaply. Each sphere has an id you choose.
type CullSphereGroup struct{ atl.Object }

// Adds a sphere. A second sphere with the same id is ignored.
//
// Parameters:
//   - id: your id for the sphere.
//   - position: the sphere's center.
//   - radius: the sphere's radius, in meters.
func (c CullSphereGroup) AddSphere(id int, position Vec3, radius float64) {
	call(c, "addSphere", id, position, radius)
}

// Removes a sphere.
//
// Parameters:
//   - id: the sphere's id.
func (c CullSphereGroup) RemoveSphere(id int) { call(c, "removeSphere", id) }

// Ids of the spheres that left and entered.
type CullSphereDelta struct {
	Removed, Added []int
}

// Checks which spheres a point moved into and out of since the last call.
//
// Parameters:
//   - position: where the point is now.
//   - innerRadius: spheres closer than this count as entered.
//   - outerRadius: spheres further than this count as left.
//
// Returns: the ids of the spheres that left and entered.
func (c CullSphereGroup) Delta(position Vec3, innerRadius, outerRadius float64) CullSphereDelta {
	r := callAll(c, "getDelta", position, innerRadius, outerRadius)
	return CullSphereDelta{At[[]int](r, 0), At[[]int](r, 1)}
}

// Lists the spheres that overlap a sphere.
//
// Parameters:
//   - position: the sphere's center.
//   - radius: the sphere's radius, in meters.
//
// Returns: the ids of the overlapping spheres.
func (c CullSphereGroup) Overlaps(position Vec3, radius float64) []int {
	return callList[int](c, "getOverlaps", position, radius)
}

// Leaves every sphere the point is in, as if it moved far away.
//
// Returns: the ids of the spheres it left.
func (c CullSphereGroup) Leave() []int { return callList[int](c, "leave") }

// Checks a creation against a blueprint, stage by stage, to guide a player building it: how much
// of each stage is done and what's wrong.
type BuilderGuide struct{ atl.Object }

// The guide's id.
//
// Returns: the id.
func (b BuilderGuide) ID() int { return callR[int](b, "getId") }

// Which stage is being built.
//
// Returns: the stage's index, starting at 0.
func (b BuilderGuide) CurrentStageIndex() int { return callR[int](b, "getCurrentStageIndex") }

// Whether every stage is built.
//
// Returns: true when the creation matches the blueprint.
func (b BuilderGuide) IsComplete() bool { return callR[bool](b, "isComplete") }

// Rechecks the creation against the blueprint. Call it whenever the creation changes.
func (b BuilderGuide) Update() { call(b, "update") }

// Removes the guide.
func (b BuilderGuide) Destroy() { call(b, "destroy") }

// What remains to be built in the current stage.
type BuilderGuideStage struct {
	BlocksLeft, PartsLeft, JointsLeft, ConnectionsLeft int
}

// Reads how much is left to build in the current stage.
//
// Returns: the remaining counts.
func (b BuilderGuide) StageInfo() BuilderGuideStage {
	t := callR[atl.Value](b, "getStageInfo")
	if t.IsNil() {
		return BuilderGuideStage{}
	}
	return BuilderGuideStage{int(t.Number("blocksLeft")), int(t.Number("partsLeft")), int(t.Number("jointsLeft")),
		int(t.Number("connectionsLeft"))}
}

// Counts of mismatches against the blueprint.
type BuilderGuideErrors struct {
	Blocks, Parts, Joints, Connections, ConnectionsReversed int
}

// Reads how many places don't match the blueprint.
//
// Returns: the mismatch counts.
func (b BuilderGuide) ErrorInfo() BuilderGuideErrors {
	t := callR[atl.Value](b, "getErrorInfo")
	if t.IsNil() {
		return BuilderGuideErrors{}
	}
	return BuilderGuideErrors{int(t.Number("blocks")), int(t.Number("parts")), int(t.Number("joints")),
		int(t.Number("connections")), int(t.Number("connectionsReversed"))}
}

// One widget of a JsonGui, found by name with JsonGui.Widget(). Client only.
type JsonWidget struct{ atl.Object }

// Shows or hides the widget.
//
// Parameters:
//   - visible: true to show it.
func (w JsonWidget) SetVisible(visible bool) { call(w, "setVisible", visible) }

// Moves the widget without changing the GUI's JSON.
//
// Parameters:
//   - x: the new x position, in 720p units.
//   - y: the new y position, in 720p units.
func (w JsonWidget) SetPosition(x, y int) { call(w, "setPosition", x, y) }

// Shows a 3D preview of an item in the widget.
//
// Parameters:
//   - item: the item's uuid.
func (w JsonWidget) SetPreview(item Uuid) { call(w, "setPreview", item) }

// Shows a 3D preview of a blueprint in the widget.
//
// Parameters:
//   - blueprintPath: the blueprint file's path.
func (w JsonWidget) SetBlueprintPreview(blueprintPath string) { call(w, "setPreview", blueprintPath) }

// Removes the widget's preview.
func (w JsonWidget) ClearPreview() { call(w, "setPreview") }

// Reads a text value stored on the widget.
//
// Parameters:
//   - key: the value's name.
//
// Returns: the stored text.
func (w JsonWidget) UserString(key string) string { return callR[string](w, "getUserString", key) }

// Stores a text value on the widget, for example to remember what it shows.
//
// Parameters:
//   - key: the value's name.
//   - value: the text to store.
func (w JsonWidget) SetUserString(key, value string) { call(w, "setUserString", key, value) }

// An effect attached to the widget.
//
// Parameters:
//   - name: the effect's name.
//
// Returns: the effect.
func (w JsonWidget) Effect(name string) Effect { return callR[Effect](w, "getEffect", name) }

// Starts an effect attached to the widget.
//
// Parameters:
//   - name: the effect's name.
func (w JsonWidget) StartEffect(name string) { call(w, "startEffect", name) }

// Stops an effect attached to the widget.
//
// Parameters:
//   - name: the effect's name.
//   - immediate: true to cut it off at once instead of letting it fade out.
func (w JsonWidget) StopEffect(name string, immediate bool) { call(w, "stopEffect", name, immediate) }

// Whether an attached effect is playing.
//
// Parameters:
//   - name: the effect's name.
//
// Returns: true while it plays.
func (w JsonWidget) IsEffectPlaying(name string) bool { return callR[bool](w, "isEffectPlaying", name) }

// Whether an attached effect has finished.
//
// Parameters:
//   - name: the effect's name.
//
// Returns: true once it's done.
func (w JsonWidget) IsEffectDone(name string) bool { return callR[bool](w, "isEffectDone", name) }

// A GUI built from a table that describes its widgets (see the game's JsonGui documentation),
// instead of from a .layout file. Re-render it with a changed table to update it. Client only.
type JsonGui struct{ atl.Object }

// Builds or updates the GUI from a description table.
//
// Parameters:
//   - dom: the table describing the widgets.
//   - forceProperties: true to apply every property again, even unchanged ones.
func (g JsonGui) Render(dom atl.Value, forceProperties bool) { call(g, "render", dom, forceProperties) }

// Finds a widget by name.
//
// Parameters:
//   - name: the widget's name.
//
// Returns: the widget.
func (g JsonGui) Widget(name string) JsonWidget { return callR[JsonWidget](g, "getWidget", name) }

// A position in 720p units.
type JsonGuiPosition struct {
	Left, Top float64
}

// Where a widget is on screen.
//
// Parameters:
//   - name: the widget's name.
//
// Returns: its position, in 720p units.
func (g JsonGui) WidgetAbsolutePosition(name string) JsonGuiPosition {
	r := callAll(g, "getWidgetAbsolutePosition", name)
	return JsonGuiPosition{At[float64](r, 0), At[float64](r, 1)}
}

// Whether the GUI is open.
//
// Returns: true while it's open.
func (g JsonGui) IsActive() bool { return callR[bool](g, "isActive") }

// Whether the GUI is hidden.
//
// Returns: true while it's hidden.
func (g JsonGui) IsHidden() bool { return callR[bool](g, "isHidden") }

// Hides or shows the GUI without closing it.
//
// Parameters:
//   - hidden: true to hide it.
func (g JsonGui) SetHidden(hidden bool) { call(g, "setHidden", hidden) }

// Closes the GUI.
func (g JsonGui) Close() { call(g, "close") }

// Removes the function the GUI runs when it closes.
func (g JsonGui) ClearOnCloseCallback() { call(g, "clearOnCloseCallback") }
