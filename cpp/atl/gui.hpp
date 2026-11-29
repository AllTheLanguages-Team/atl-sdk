// GUIs (sm.gui): layouts, the game's built-in GUIs, and HUD, text and fade helpers.
// Copyright (c) 2026 The ATL Team.

#pragma once

#include "callback.hpp"
#include "sm.hpp"

namespace atl::detail {

/// Bookkeeping for one GUI created by the mod: its owner script, close behaviour and bound callbacks.
struct GuiRecord {
    Value gui;
    atl_value owner = 0;
    bool destroyOnClose = false;
    bool closeHooked = false;
    Function<void()> userOnClose;
    Vector<int> callbacks;
};

/// Every tracked GUI; a Gui refers to its record by index.
inline Vector<GuiRecord *> &guiRecords() {
    static Vector<GuiRecord *> records;
    return records;
}

/// Frees a record's callbacks and, if destroyGui, destroys the GUI itself.
inline void releaseGuiRecord(int index, bool destroyGui) {
    auto &records = guiRecords();
    if (index < 0 || static_cast<size_t>(index) >= records.size() || !records[index]) return;
    GuiRecord *rec = records[index];
    records[index] = nullptr;
    for (int id : rec->callbacks) unbindCallback(id);
    if (destroyGui) {
        Value destroy = rec->gui["destroy"];
        (void)destroy.tryCall(rec->gui);
    }
    deferred().push([rec] { delete rec; });
}

/// A script's GUIs lose their callbacks when one side of it goes away, and are
/// destroyed too when the script itself is destroyed.
inline void releaseGuisOwnedBy(atl_value self, bool destroying) {
    auto &records = guiRecords();
    for (size_t i = 0; i < records.size(); i++)
        if (records[i] && records[i]->owner == self) releaseGuiRecord(static_cast<int>(i), destroying);
}
/// Registers the cleanup above.
inline const bool guiCleanupRegistered = registerCleanup(&releaseGuisOwnedBy);

}

namespace sm {

/// Options for Gui::fromLayout. Unset fields keep the layout's own settings.
struct GuiOptions {
    bool destroyOnClose = false;
    Optional<bool> isHud;
    Optional<bool> isInteractive;
    Optional<bool> needsCursor;
    Optional<bool> hidesHotbar;
    Optional<bool> isOverlapped;
    Optional<double> backgroundAlpha;
};

/// A GUI (GuiInterface). Callbacks take lambdas, and GUIs created through this class
/// are destroyed with the script that created them, along with their callbacks.
class Gui : public atl::Object {
public:
    /// A null GUI.
    Gui() = default;
    /// Wraps an existing Lua GuiInterface without tracking it.
    explicit Gui(atl::Value v) : atl::Object(atl::move(v)) {}

    /// [client] Creates a GUI from a .layout file.
    static Gui fromLayout(StringView layout, const GuiOptions &o = {}) {
        Value settings = Value::table();
        if (o.isHud) settings.set("isHud", *o.isHud);
        if (o.isInteractive) settings.set("isInteractive", *o.isInteractive);
        if (o.needsCursor) settings.set("needsCursor", *o.needsCursor);
        if (o.hidesHotbar) settings.set("hidesHotbar", *o.hidesHotbar);
        if (o.isOverlapped) settings.set("isOverlapped", *o.isOverlapped);
        if (o.backgroundAlpha) settings.set("backgroundAlpha", *o.backgroundAlpha);
        Gui gui(ATL_GLOBAL("sm.gui.createGuiFromLayout").call(layout, o.destroyOnClose, settings));
        gui.track(o.destroyOnClose);
        return gui;
    }
    /// [client] Creates a built-in GUI by its sm.gui factory name, e.g. "createContainerGui".
    static Gui builtin(StringView factory, bool destroyOnClose = false) {
        Value fn = ATL_GLOBAL("sm.gui")[factory];
        Gui gui(fn.call(destroyOnClose));
        gui.track(destroyOnClose);
        return gui;
    }
    /// [client] Creates a GUI shown in the world (a marker or icon), optionally from a layout.
    static Gui worldIcon(int width, int height, Optional<String> layout = atl::none, bool destroyOnClose = false) {
        Gui gui(ATL_GLOBAL("sm.gui.createWorldIconGui").call(width, height, layout, destroyOnClose));
        gui.track(destroyOnClose);
        return gui;
    }
    /// Takes over a GuiInterface created elsewhere, so its callbacks are cleaned up with this script.
    static Gui adopt(Value gui, bool destroyOnClose = false) {
        Gui g(atl::move(gui));
        g.track(destroyOnClose);
        return g;
    }

    /// Opens / closes the GUI.
    void open() const { call("open"); }
    void close() const { call("close"); }
    /// True while open.
    bool isActive() const { return call<bool>("isActive"); }
    /// Destroys the GUI and frees its callbacks.
    void destroy() {
        if (record_ >= 0) atl::detail::releaseGuiRecord(record_, true);
        else call("destroy");
        record_ = -1;
    }

    /// Sets a widget's text, visibility, image or color.
    void setText(StringView widget, StringView text) const { call("setText", widget, text); }
    void setVisible(StringView widget, bool visible) const { call("setVisible", widget, visible); }
    void setImage(StringView widget, StringView imagePath) const { call("setImage", widget, imagePath); }
    void setColor(StringView widget, Color c) const { call("setColor", widget, c); }
    /// Shows an item's icon / 3D preview in a widget.
    void setIconImage(StringView widget, const Uuid &item) const { call("setIconImage", widget, item); }
    void setMeshPreview(StringView widget, const Uuid &item) const { call("setMeshPreview", widget, item); }
    /// Sets a button's pressed or enabled state.
    void setButtonState(StringView widget, bool pressed) const { call("setButtonState", widget, pressed); }
    void setButtonEnabled(StringView widget, bool enabled) const { call("setButtonEnabled", widget, enabled); }
    /// Sets a widget's state.
    void setWidgetState(StringView widget, int state) const { call("setWidgetState", widget, state); }
    /// Gives a widget keyboard focus.
    void setFocus(StringView widget) const { call("setFocus", widget); }
    /// Passes data to a widget.
    void setData(StringView widget, const Value &data) const { call("setData", widget, data); }

    /// Sets a slider's range and position together, or separately.
    void setSliderData(StringView slider, int range, int position) const { call("setSliderData", slider, range, position); }
    void setSliderPosition(StringView slider, int position) const { call("setSliderPosition", slider, position); }
    void setSliderRange(StringView slider, int range) const { call("setSliderRange", slider, range); }

    /// Shows a container's items in a grid.
    void setContainer(StringView grid, const Container &c) const { call("setContainer", grid, c); }
    /// Sets the number of cells in a grid.
    void setGridSize(StringView grid, int size) const { call("setGridSize", grid, size); }
    /// Adds / replaces a grid item.
    void addGridItem(StringView grid, const Value &item) const { call("addGridItem", grid, item); }
    void setGridItem(StringView grid, int index, const Value &item) const { call("setGridItem", grid, index, item); }
    /// Removes every grid item.
    void clearGrid(StringView grid) const { call("clearGrid", grid); }

    /// Adds an item to a list, with optional data.
    void addListItem(StringView list, StringView item, const Value &data = {}) const {
        call("addListItem", list, item, data);
    }
    /// Removes every list item.
    void clearList(StringView list) const { call("clearList", list); }
    /// Selects a list item.
    void setSelectedListItem(StringView list, StringView item) const { call("setSelectedListItem", list, item); }

    /// Plays / stops a widget effect.
    void playEffect(StringView widget, StringView effect, bool restart = true) const {
        call("playEffect", widget, effect, restart);
    }
    void stopEffect(StringView widget, StringView effect, bool immediate = false) const {
        call("stopEffect", widget, effect, immediate);
    }

    /// For world GUIs (worldIcon): attaches the GUI to an object, optionally to a bone.
    template <class Host> void setHost(const Host &host, StringView bone = {}) const {
        if (bone.empty()) call("setHost", host);
        else call("setHost", host, bone);
    }
    /// For world GUIs: sets / reads the world position.
    void setWorldPosition(Vec3 p) const { call("setWorldPosition", p); }
    Vec3 worldPosition() const { return call<Vec3>("getWorldPosition"); }
    /// For world GUIs: whether it hides when the view is blocked.
    void setRequireLineOfSight(bool required) const { call("setRequireLineOfSight", required); }
    /// For world GUIs: the distance beyond which it isn't drawn.
    void setMaxRenderDistance(double d) const { call("setMaxRenderDistance", d); }
    /// For world GUIs: the distance over which it fades out.
    void setFadeRange(double range) const { call("setFadeRange", range); }

    /// Effects played when the GUI opens and closes.
    void setOpenCloseEffect(StringView openEffect, StringView closeEffect) const {
        call("setOpenCloseEffect", openEffect, closeEffect);
    }
    /// Selects a drop-down item.
    void setSelectedDropDownItem(StringView dropDown, StringView item) const {
        call("setSelectedDropDownItem", dropDown, item);
    }
    /// Limits how far a slider can move.
    void setSliderRangeLimit(StringView slider, int limit) const { call("setSliderRangeLimit", slider, limit); }
    /// Shows an item icon by resource/group/name (see gui::itemIcon).
    void setItemIcon(StringView imageBox, StringView resource, StringView group, StringView name) const {
        call("setItemIcon", imageBox, resource, group, name);
    }

    /// Describes a grid for createGrid.
    struct GridSpec {
        StringView type;
        StringView layout;
        int itemWidth = 0, itemHeight = 0, itemCount = 0;
    };
    /// Creates a grid in a widget.
    void createGrid(StringView grid, const GridSpec &spec) const {
        Value t = Value::table();
        t.set("type", spec.type).set("layout", spec.layout).set("itemWidth", spec.itemWidth);
        t.set("itemHeight", spec.itemHeight).set("itemCount", spec.itemCount);
        call("createGridFromJson", grid, t);
    }
    /// Adds grid items from a JSON file.
    void addGridItemsFromFile(StringView grid, StringView jsonPath, const Value &additionalData = {}) const {
        call("addGridItemsFromFile", grid, jsonPath, additionalData);
    }
    /// Shows several containers' items in a grid.
    void setContainers(StringView grid, const Vector<Container> &containers) const {
        call("setContainers", grid, containers);
    }
    /// Plays / stops an effect on one grid item.
    void playGridEffect(StringView grid, int index, StringView effect, bool restart = true) const {
        call("playGridEffect", grid, index, effect, restart);
    }
    void stopGridEffect(StringView grid, int index, StringView effect) const {
        call("stopGridEffect", grid, index, effect);
    }

    /// For the survival HUD: adds to / removes from the pickup display.
    void addToPickupDisplay(const Uuid &item, int amount) const { call("addToPickupDisplay", item, amount); }
    void removeFromPickupDisplay(const Uuid &item, int amount) const { call("removeFromPickupDisplay", item, amount); }

    /// For gui::createCompassHudGui: adds an icon to the compass.
    void compassAddIcon(StringView icon, Optional<String> image = atl::none, bool showDistance = false,
                        Optional<int> width = atl::none, Optional<int> height = atl::none) const {
        call("compassAddIcon", icon, image, showDistance, width, height);
    }
    /// Removes a compass icon.
    void compassRemoveIcon(StringView icon) const { call("compassRemoveIcon", icon); }
    /// Places a compass icon at a world position.
    void compassSetIconWorldPosition(StringView icon, Vec3 position, const World &world = {}) const {
        call("compassSetIconWorldPosition", icon, position, world);
    }
    /// Makes a compass icon follow an object.
    template <class Host> void compassSetIconHost(StringView icon, const Host &host, StringView joint = {}) const {
        if (joint.empty()) call("compassSetIconHost", icon, host);
        else call("compassSetIconHost", icon, host, joint);
    }
    /// Whether a compass icon stacks with nearby icons.
    void compassSetIconStacking(StringView icon, bool stacking) const { call("compassSetIconStacking", icon, stacking); }
    /// Plays a ping effect on a compass icon.
    void compassPingMarker(StringView icon, StringView effect, Optional<Color> color = atl::none) const {
        call("compassPingMarker", icon, effect, color);
    }

    /// A quest task shown by trackQuest (for gui::createQuestTrackerGui).
    struct QuestTask {
        String name;
        String text;
        int count = 0;
        int target = 0;
        bool complete = false;
    };
    /// Shows a quest in the tracker.
    void trackQuest(StringView name, StringView title, bool mainQuest, const Vector<QuestTask> &tasks,
                    Optional<String> icon = atl::none) const {
        Value list = Value::table();
        for (const QuestTask &t : tasks) {
            Value e = Value::table();
            e.set("name", t.name).set("text", t.text).set("count", t.count).set("target", t.target);
            e.set("complete", t.complete);
            list.append(e);
        }
        call("trackQuest", name, title, mainQuest, list, icon);
    }
    /// Removes a quest from the tracker.
    void untrackQuest(StringView name) const { call("untrackQuest", name); }


    /// Called when a button is clicked.
    Gui &onButton(StringView button, atl::Function<void()> fn) {
        return bind("setButtonCallback", button, [fn](const Value &) { fn(); });
    }
    /// Called with an edit box's text whenever it changes.
    Gui &onTextChanged(StringView editBox, atl::Function<void(String)> fn) {
        return bind("setTextChangedCallback", editBox, [fn](const Value &a) { fn(a[2].toString()); });
    }
    /// Called with an edit box's text when Enter is pressed.
    Gui &onTextAccepted(StringView editBox, atl::Function<void(String)> fn) {
        return bind("setTextAcceptedCallback", editBox, [fn](const Value &a) { fn(a[2].toString()); });
    }
    /// Called with a slider's new position.
    Gui &onSlider(StringView slider, atl::Function<void(int)> fn) {
        return bind("setSliderCallback", slider, [fn](const Value &a) { fn(static_cast<int>(a[2].toNumber())); });
    }
    /// Turns a widget into a horizontal / vertical slider, called with its new position.
    Gui &horizontalSlider(StringView widget, int range, int value, atl::Function<void(int)> fn, bool numbered = false) {
        String name = bindHandler([fn](const Value &a) { fn(static_cast<int>(a[1].toNumber())); });
        call("createHorizontalSlider", widget, range, value, name, numbered);
        return *this;
    }
    Gui &verticalSlider(StringView widget, int range, int value, atl::Function<void(int)> fn) {
        String name = bindHandler([fn](const Value &a) { fn(static_cast<int>(a[1].toNumber())); });
        call("createVerticalSlider", widget, range, value, name);
        return *this;
    }
    /// Turns a widget into a drop-down, called with the selected option.
    Gui &dropDown(StringView widget, const Vector<String> &options, atl::Function<void(String)> fn) {
        String name = bindHandler([fn](const Value &a) { fn(a[1].toString()); });
        call("createDropDown", widget, name, options);
        return *this;
    }
    /// Called with the index and item data when a grid button is clicked.
    Gui &onGridButton(StringView button, atl::Function<void(int, Value)> fn) {
        return bind("setGridButtonCallback", button,
                    [fn](const Value &a) { fn(static_cast<int>(a[2].toNumber()), a[3]); });
    }
    /// Called with the index and item data when a grid item is clicked.
    Gui &onGridItemClicked(StringView grid, atl::Function<void(int, Value)> fn) {
        return bind("setGridItemClickedCallback", grid,
                    [fn](const Value &a) { fn(static_cast<int>(a[2].toNumber()), a[3]); });
    }
    /// Called when a list item is selected (engine-defined arguments).
    Gui &onListSelection(StringView list, atl::Function<void(Value args)> fn) {
        return bind("setListSelectionCallback", list, [fn](const Value &a) { fn(a); });
    }
    /// Called when the GUI opens.
    Gui &onOpen(atl::Function<void()> fn) {
        String name = bindHandler([fn](const Value &) { fn(); });
        call("setOnOpenCallback", name);
        return *this;
    }
    /// Called when the GUI closes.
    Gui &onClose(atl::Function<void()> fn) {
        record().userOnClose = atl::move(fn);
        hookClose();
        return *this;
    }
    /// Removes the onClose handler (a destroyOnClose GUI is still cleaned up when it closes).
    Gui &clearOnClose() {
        auto &rec = record();
        rec.userOnClose = {};
        if (!rec.destroyOnClose && rec.closeHooked) {
            call("clearOnCloseCallback");
            rec.closeHooked = false;
        }
        return *this;
    }
    /// Called when a grid item changes (engine-defined arguments, e.g. grid, index, item).
    Gui &onGridItemChanged(StringView grid, atl::Function<void(Value args)> fn) {
        return bind("setGridItemChangedCallback", grid, [fn](const Value &a) { fn(a); });
    }
    /// Called when the mouse enters or leaves a grid item (engine-defined arguments).
    Gui &onGridMouseFocus(StringView button, atl::Function<void(Value args)> fn) {
        return bind("setGridMouseFocusCallback", button, [fn](const Value &a) { fn(a); });
    }
    /// For dress bot GUIs: called with the unlocked customization item.
    Gui &onDressbotUnlock(atl::Function<void(Uuid)> fn) {
        String name = bindHandler([fn](const Value &a) { fn(a[1].as<Uuid>()); });
        call("setDressbotUnlockCallback", name);
        return *this;
    }

private:
    /// This GUI's record, creating it if needed.
    atl::detail::GuiRecord &record() {
        if (record_ < 0) track(false);
        return *atl::detail::guiRecords()[record_];
    }

    /// Registers the GUI so it's cleaned up with the current script.
    void track(bool destroyOnClose) {
        auto *rec = new atl::detail::GuiRecord();
        rec->gui = v_;
        rec->owner = atl::detail::currentSelf();
        rec->destroyOnClose = destroyOnClose;
        auto &records = atl::detail::guiRecords();
        records.push(rec);
        record_ = static_cast<int>(records.size() - 1);
        if (destroyOnClose && !v_.isNil()) hookClose();
    }

    /// Installs the internal on-close handler (user callback and destroyOnClose cleanup).
    void hookClose() {
        auto &rec = record();
        if (rec.closeHooked) return;
        rec.closeHooked = true;
        int index = record_;
        String name = bindHandler([index](const Value &) {
            auto &records = atl::detail::guiRecords();
            atl::detail::GuiRecord *r = records[index];
            if (!r) return;
            if (r->userOnClose) r->userOnClose();
            if (r->destroyOnClose) atl::detail::releaseGuiRecord(index, false);
        });
        call("setOnCloseCallback", name);
    }

    /// Binds a callback owned by this GUI and returns its Lua method name.
    template <class F> String bindHandler(F fn) {
        int id;
        String name = atl::detail::bindCallback(atl::move(fn), &id);
        record().callbacks.push(id);
        return name;
    }

    /// Binds a callback and passes its name to a GuiInterface setter.
    template <class F> Gui &bind(StringView setter, StringView widget, F fn) {
        String name = bindHandler(atl::move(fn));
        v_.method<void>(setter, widget, name);
        return *this;
    }

    int record_ = -1;
};


namespace gui {

/// The game's built-in GUIs, e.g. gui::createContainerGui(). All [client].
/// Each creates the GUI its name says, tracked like Gui::fromLayout.
inline Gui createAmmunitionContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createAmmunitionContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createBatteryContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createBatteryContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createChallengeHUDGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createChallengeHUDGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createChallengeMessageGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createChallengeMessageGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createCharacterCustomizationGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createCharacterCustomizationGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createChemicalContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createChemicalContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createCompassHudGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createCompassHudGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createCraftBotGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createCraftBotGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createDressBotGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createDressBotGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createEngineGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createEngineGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createFertilizerContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createFertilizerContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createGasContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createGasContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createGlowstickContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createGlowstickContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createHideoutGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createHideoutGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createLogbookGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createLogbookGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createMechanicStationGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createMechanicStationGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createMininghubDispenserGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createMininghubDispenserGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createNameTagGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createNameTagGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createOreCrusherContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createOreCrusherContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createPortableCrafterGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createPortableCrafterGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createProspectorContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createProspectorContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createQuestTrackerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createQuestTrackerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createRefineryContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createRefineryContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createSawbotGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createSawbotGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createSeatGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createSeatGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createSeatUpgradeGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createSeatUpgradeGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createSeedContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createSeedContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createSteeringBearingGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createSteeringBearingGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createSurvivalHudGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createSurvivalHudGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createWaterContainerGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createWaterContainerGui").call(destroyOnClose), destroyOnClose);
}
inline Gui createWorkbenchGui(bool destroyOnClose = false) {
    return Gui::adopt(ATL_GLOBAL("sm.gui.createWorkbenchGui").call(destroyOnClose), destroyOnClose);
}

/// [client] A size in pixels or 720p GUI units.
struct Size {
    double width = 0, height = 0;
};
/// [client] The screen size in pixels.
inline Size screenSize() {
    auto r = ATL_GLOBAL("sm.gui.getScreenSize").callAll();
    return {r.size() > 0 ? r[0].toNumber() : 0, r.size() > 1 ? r[1].toNumber() : 0};
}
/// [client] The size (in 720p GUI units) needed to show `text` in `font`.
inline Size computeTextSize(StringView text, StringView font, StringView align, Optional<double> maxWidth = atl::none,
                            bool replaceTags = true) {
    auto r = ATL_GLOBAL("sm.gui.computeTextSize").callAll(text, font, align, maxWidth, replaceTags);
    return {r.size() > 0 ? r[0].toNumber() : 0, r.size() > 1 ? r[1].toNumber() : 0};
}
/// [client] The game's language.
inline String currentLanguage() { return ATL_GLOBAL("sm.gui.getCurrentLanguage").call<String>(); }
/// [client] Replaces "#{TAG}" localization tags with the current language's text.
inline String translate(StringView text) { return ATL_GLOBAL("sm.gui.translateLocalizationTags").call<String>(text); }
/// Formats ticks as "HH:MM:SS".
inline String ticksToTimeString(int ticks) { return ATL_GLOBAL("sm.gui.ticksToTimeString").call<String>(ticks); }

/// What Gui::setItemIcon needs to show an item.
struct ItemIcon {
    String resource, group, name;
};
/// Looks up an item's icon.
inline ItemIcon itemIcon(const Uuid &item) {
    Value t = ATL_GLOBAL("sm.gui.getItemIconFromUuid").call(item);
    if (t.isNil()) return {};
    return {t.get<String>("itemResource"), t.get<String>("group"), t.get<String>("name")};
}

/// [client] True while any GUI is open.
inline bool hasActiveGui() { return ATL_GLOBAL("sm.gui.hasActiveGui").call<bool>(); }
/// [client] Hides or shows the whole HUD / the hotbar.
inline void hideGui(bool hide) { ATL_GLOBAL("sm.gui.hideGui").call<void>(hide); }
inline void hideHotbar(bool hide) { ATL_GLOBAL("sm.gui.hideHotbar").call<void>(hide); }
/// [client] Blocks the in-game menu.
inline void blockInGameMenu(bool block) { ATL_GLOBAL("sm.gui.blockInGameMenu").call<void>(block); }
/// [client] Fills the circle around the crosshair, 0..1.
inline void setProgressFraction(double fraction) { ATL_GLOBAL("sm.gui.setProgressFraction").call<void>(fraction); }
/// [client] Dev mode: shows text above a character's head.
inline void setCharacterDebugText(const Character &c, StringView text, bool clear = true) {
    ATL_GLOBAL("sm.gui.setCharacterDebugText").call<void>(c, text, clear);
}
/// [client] Called for generic notification popups (engine-defined arguments).
inline void onDisplayMessage(atl::Function<void(Value args)> fn) {
    ATL_GLOBAL("sm.gui.bindDisplayMessageCallback").call<void>(detail::callbackName([fn](const Value &a) { fn(a); }));
}

/// [client] Fades the screen to black.
inline void startFadeToBlack(double duration, double timeout) {
    ATL_GLOBAL("sm.gui.startFadeToBlack").call<void>(duration, timeout);
}
/// [client] Fades out, waits for the world to load, fades back in.
inline void startFadeToBlackWaitForWorld(double duration, double timeout) {
    ATL_GLOBAL("sm.gui.startFadeToBlackWaitForWorld").call<void>(duration, timeout);
}
/// [client] Fades back in from black.
inline void endFadeToBlack(double duration, bool force = false) {
    ATL_GLOBAL("sm.gui.endFadeToBlack").call<void>(duration, force);
}
/// [client] Leaves to the main menu.
inline void exitToMenu() { ATL_GLOBAL("sm.gui.exitToMenu").call<void>(); }

/// [client] Opens the garage creation import GUI.
inline void openGarageImportGui() { ATL_GLOBAL("sm.gui.openGarageImportGui").call<void>(); }
/// [client] Sets the container the garage import GUI uses.
inline void setGarageImportGuiStorage(const Container &c) { ATL_GLOBAL("sm.gui.setGarageImportGuiStorage").call<void>(c); }
/// [client] Called when a garage import button is pressed (engine-defined arguments).
inline void onGarageButton(atl::Function<void(Value args)> fn) {
    ATL_GLOBAL("sm.gui.setGarageButtonCallback").call<void>(detail::callbackName([fn](const Value &a) { fn(a); }));
}
/// [client] Called when a garage import fails (engine-defined arguments).
inline void onGarageError(atl::Function<void(Value args)> fn) {
    ATL_GLOBAL("sm.gui.setGarageErrorCallback").call<void>(detail::callbackName([fn](const Value &a) { fn(a); }));
}

} // namespace gui

} // namespace sm
