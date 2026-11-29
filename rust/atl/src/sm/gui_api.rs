// GUIs (sm.gui): layouts, the game's built-in GUIs, and HUD, text and fade helpers.
// Copyright (c) 2026 The ATL Team.

use super::*;

struct GuiRecord {
    gui: Value,
    owner: crate::sys::Handle,
    destroy_on_close: bool,
    close_hooked: bool,
    user_on_close: Option<Box<dyn FnMut()>>,
    callbacks: Vec<i32>,
}

static GUI_RECORDS: crate::value::Global<Vec<Option<GuiRecord>>> = crate::value::Global::new(Vec::new());

fn gui_records() -> &'static mut Vec<Option<GuiRecord>> {
    unsafe { GUI_RECORDS.get() }
}

/// Frees a record's callbacks and, if `destroy_gui`, destroys the GUI itself.
fn release_gui_record(index: i32, destroy_gui: bool) {
    let Some(rec) = gui_records().get_mut(index as usize).and_then(Option::take) else { return };
    for id in &rec.callbacks {
        crate::callback::unbind_callback(*id);
    }
    if destroy_gui {
        let destroy = rec.gui.field("destroy");
        let _ = destroy.try_call((&rec.gui,));
    }
}

/// Destroys the GUIs a script created when it is destroyed.
fn release_guis_owned_by(self_h: crate::sys::Handle, destroying: bool) {
    let owned: Vec<i32> = gui_records()
        .iter()
        .enumerate()
        .filter(|(_, r)| r.as_ref().is_some_and(|r| r.owner == self_h))
        .map(|(i, _)| i as i32)
        .collect();
    for i in owned {
        release_gui_record(i, destroying);
    }
}

/// A GUI window or HUD element (Lua's GuiInterface). Create one from a .layout file with
/// from_layout(), or use one of the game's own with the gui:: functions. Button presses, sliders
/// and other events call closures you pass to on_button(), on_slider() and the like.
///
/// A GUI made through this class is destroyed with the script that created it, and its closures are
/// freed with it. Client only.
#[derive(Clone, Default)]
pub struct Gui {
    v: Value,
    record: i32,
}

impl Object for Gui {
    const LUA_TYPE: &'static str = "GuiInterface";
    fn value(&self) -> &Value {
        &self.v
    }
    fn from_value(v: Value) -> Self {
        Gui { v, record: -1 }
    }
}
impl IntoLua for Gui {
    fn to_arg(&self) -> crate::Arg<'_> {
        crate::Arg::Handle(self.v.handle())
    }
}
impl FromLua for Gui {
    fn from_lua(v: &Value) -> Self {
        Gui { v: v.clone(), record: -1 }
    }
}
impl PartialEq for Gui {
    fn eq(&self, o: &Gui) -> bool {
        self.v == o.v
    }
}
impl core::fmt::Display for Gui {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.v, f)
    }
}

/// Options for Gui::from_layout(). Fields left empty keep the layout file's own settings.
/// - `destroy_on_close`: destroy the GUI when it closes, instead of keeping it to open again.
/// - `is_hud`: show it as part of the HUD rather than as a window.
/// - `is_interactive`: let the player click it.
/// - `needs_cursor`: show the mouse cursor while it's open.
/// - `hides_hotbar`: hide the hotbar while it's open.
/// - `is_overlapped`: let other GUIs open on top of it.
/// - `background_alpha`: how dark the background behind it is, from 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct GuiOptions {
    pub destroy_on_close: bool,
    pub is_hud: Option<bool>,
    pub is_interactive: Option<bool>,
    pub needs_cursor: Option<bool>,
    pub hides_hotbar: Option<bool>,
    pub is_overlapped: Option<bool>,
    pub background_alpha: Option<f64>,
}

/// Describes a grid for create_grid(): the kind of grid, the layout of each item, the item size in
/// pixels, and how many items it holds.
#[derive(Clone, Debug, Default)]
pub struct GridSpec {
    pub kind: String,
    pub layout: String,
    pub item_width: i32,
    pub item_height: i32,
    pub item_count: i32,
}

/// One task of a quest for track_quest(): its text, how many of it are done (`count`) out of how
/// many (`target`), and whether it's complete.
#[derive(Clone, Debug, Default)]
pub struct QuestTask {
    pub name: String,
    pub text: String,
    pub count: i32,
    pub target: i32,
    pub complete: bool,
}

impl Gui {
    /// The wrapped Lua GuiInterface, for passing to functions that take a Value.
    ///
    /// # Returns
    /// The value.
    pub fn value(&self) -> &Value {
        &self.v
    }

    /// Whether this holds no GUI at all.
    ///
    /// # Returns
    /// True if it holds nothing.
    pub fn is_nil(&self) -> bool {
        self.v.is_nil()
    }

    /// [client] Creates a GUI from a .layout file made in the game's layout editor.
    ///
    /// # Arguments
    /// * `layout` - the layout file's path, such as "$CONTENT_DATA/Gui/Layouts/Panel.layout".
    /// * `o` - options such as destroyOnClose and needsCursor.
    ///
    /// # Returns
    /// The GUI, closed. Call open() to show it.
    pub fn from_layout(layout: &str, o: &GuiOptions) -> Gui {
        let settings = Value::table();
        if let Some(v) = o.is_hud {
            settings.set("isHud", &v);
        }
        if let Some(v) = o.is_interactive {
            settings.set("isInteractive", &v);
        }
        if let Some(v) = o.needs_cursor {
            settings.set("needsCursor", &v);
        }
        if let Some(v) = o.hides_hotbar {
            settings.set("hidesHotbar", &v);
        }
        if let Some(v) = o.is_overlapped {
            settings.set("isOverlapped", &v);
        }
        if let Some(v) = o.background_alpha {
            settings.set("backgroundAlpha", &v);
        }
        let v = global!("sm.gui.createGuiFromLayout").call((layout, o.destroy_on_close, &settings));
        Gui::adopt(v, o.destroy_on_close)
    }

    /// [client] Creates one of the game's own GUIs by the name of its sm.gui function.
    ///
    /// # Arguments
    /// * `factory` - the function's name, such as "createContainerGui".
    /// * `destroy_on_close` - true to destroy the GUI when it closes.
    ///
    /// # Returns
    /// The GUI, closed.
    pub fn builtin(factory: &str, destroy_on_close: bool) -> Gui {
        let f = global!("sm.gui").field(factory);
        Gui::adopt(f.call((destroy_on_close,)), destroy_on_close)
    }

    /// [client] Creates a GUI drawn in the world instead of on the screen, such as a marker above a
    /// part. Place it with set_host() or set_world_position().
    ///
    /// # Arguments
    /// * `width` - its width, in pixels.
    /// * `height` - its height, in pixels.
    /// * `layout` - a layout file to fill it with. Pass None for an empty icon.
    /// * `destroy_on_close` - true to destroy the GUI when it closes.
    ///
    /// # Returns
    /// The GUI.
    pub fn world_icon(width: i32, height: i32, layout: Option<&str>, destroy_on_close: bool) -> Gui {
        let v = global!("sm.gui.createWorldIconGui").call((width, height, layout, destroy_on_close));
        Gui::adopt(v, destroy_on_close)
    }

    /// Takes over a GuiInterface that was created somewhere else, such as by a Lua mod, so its closures
    /// are cleaned up with this script.
    ///
    /// # Arguments
    /// * `gui` - the Lua GuiInterface.
    /// * `destroy_on_close` - true to destroy the GUI when it closes.
    ///
    /// # Returns
    /// The GUI.
    pub fn adopt(gui: Value, destroy_on_close: bool) -> Gui {
        let mut g = Gui { v: gui, record: -1 };
        g.track(destroy_on_close);
        g
    }

    /// Destroys the GUI now and frees its closures.
    pub fn destroy(&mut self) {
        if self.record >= 0 {
            release_gui_record(self.record, true);
        } else {
            self.method::<()>("destroy", ());
        }
        self.record = -1;
    }

    /// For world GUIs: attaches the GUI to an object so it follows it.
    ///
    /// # Arguments
    /// * `host` - the shape, character or other object to follow.
    /// * `bone` - a bone of the host to follow, for animated characters. Pass "" to follow the
    ///   host itself.
    pub fn set_host(&self, host: &impl IntoLua, bone: &str) {
        if bone.is_empty() {
            self.method("setHost", (host,))
        } else {
            self.method("setHost", (host, bone))
        }
    }

    /// Creates a grid of items inside a widget.
    ///
    /// # Arguments
    /// * `grid` - the widget's name in the layout.
    /// * `spec` - the grid's type, item layout, item size and item count.
    pub fn create_grid(&self, grid: &str, spec: &GridSpec) {
        let t = Value::table();
        t.set("type", &spec.kind).set("layout", &spec.layout).set("itemWidth", &spec.item_width);
        t.set("itemHeight", &spec.item_height).set("itemCount", &spec.item_count);
        self.method("createGridFromJson", (grid, &t))
    }

    /// For the compass HUD: makes an icon point at an object as it moves.
    ///
    /// # Arguments
    /// * `icon` - the icon's name.
    /// * `host` - the object to point at.
    /// * `joint` - a joint or bone of the host to point at. Pass "" for the host itself.
    pub fn compass_set_icon_host(&self, icon: &str, host: &impl IntoLua, joint: &str) {
        if joint.is_empty() {
            self.method("compassSetIconHost", (icon, host))
        } else {
            self.method("compassSetIconHost", (icon, host, joint))
        }
    }

    /// For the quest tracker HUD: shows a quest and its tasks.
    ///
    /// # Arguments
    /// * `name` - a name for the quest, used to update or remove it.
    /// * `title` - the quest's title.
    /// * `main_quest` - true to show it as a main quest.
    /// * `tasks` - the quest's tasks.
    /// * `icon` - the quest's icon. Pass None for the default.
    pub fn track_quest(&self, name: &str, title: &str, main_quest: bool, tasks: &[QuestTask], icon: Option<&str>) {
        let list = Value::table();
        for t in tasks {
            let e = Value::table();
            e.set("name", &t.name).set("text", &t.text).set("count", &t.count).set("target", &t.target);
            e.set("complete", &t.complete);
            list.append(&e);
        }
        self.method("trackQuest", (name, title, main_quest, &list, icon))
    }

    /// Runs a function when a button is clicked.
    ///
    /// # Arguments
    /// * `button` - the button's name in the layout.
    /// * `f` - called on each click.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_button(&mut self, button: &str, mut f: impl FnMut() + 'static) -> &mut Self {
        self.bind("setButtonCallback", button, move |_| f())
    }

    /// Runs a function whenever the text in an edit box changes.
    ///
    /// # Arguments
    /// * `edit_box` - the edit box's name in the layout.
    /// * `f` - called with the new text.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_text_changed(&mut self, edit_box: &str, mut f: impl FnMut(String) + 'static) -> &mut Self {
        self.bind("setTextChangedCallback", edit_box, move |a| f(a.field(2).to_lua_string()))
    }

    /// Runs a function when the player presses Enter in an edit box.
    ///
    /// # Arguments
    /// * `edit_box` - the edit box's name in the layout.
    /// * `f` - called with the text.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_text_accepted(&mut self, edit_box: &str, mut f: impl FnMut(String) + 'static) -> &mut Self {
        self.bind("setTextAcceptedCallback", edit_box, move |a| f(a.field(2).to_lua_string()))
    }

    /// Runs a function when a slider moves.
    ///
    /// # Arguments
    /// * `slider` - the slider's name in the layout.
    /// * `f` - called with the new position.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_slider(&mut self, slider: &str, mut f: impl FnMut(i32) + 'static) -> &mut Self {
        self.bind("setSliderCallback", slider, move |a| f(a.field(2).to_number() as i32))
    }

    /// Turns a widget into a horizontal slider.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `range` - the number of steps.
    /// * `value` - the starting step.
    /// * `numbered` - called with the new position when it moves.
    /// * `f` - true to show step numbers.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn horizontal_slider(
        &mut self,
        widget: &str,
        range: i32,
        value: i32,
        numbered: bool,
        mut f: impl FnMut(i32) + 'static,
    ) -> &mut Self {
        let name = self.bind_handler(move |a| f(a.field(1).to_number() as i32));
        self.method::<()>("createHorizontalSlider", (widget, range, value, name, numbered));
        self
    }

    /// Turns a widget into a vertical slider.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `range` - the number of steps.
    /// * `value` - the starting step.
    /// * `f` - called with the new position when it moves.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn vertical_slider(&mut self, widget: &str, range: i32, value: i32, mut f: impl FnMut(i32) + 'static) -> &mut Self {
        let name = self.bind_handler(move |a| f(a.field(1).to_number() as i32));
        self.method::<()>("createVerticalSlider", (widget, range, value, name));
        self
    }

    /// Turns a widget into a drop-down list of options.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `options` - the options, in order.
    /// * `f` - called with the option the player picks.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn drop_down(&mut self, widget: &str, options: &[String], mut f: impl FnMut(String) + 'static) -> &mut Self {
        let name = self.bind_handler(move |a| f(a.field(1).to_lua_string()));
        self.method::<()>("createDropDown", (widget, name, options));
        self
    }

    /// Runs a function when a button inside a grid item is clicked.
    ///
    /// # Arguments
    /// * `button` - the button's name in the grid item's layout.
    /// * `f` - called with the item's position and data.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_grid_button(&mut self, button: &str, mut f: impl FnMut(i32, Value) + 'static) -> &mut Self {
        self.bind("setGridButtonCallback", button, move |a| f(a.field(2).to_number() as i32, a.field(3)))
    }

    /// Runs a function when a grid item is clicked.
    ///
    /// # Arguments
    /// * `grid` - the grid's name in the layout.
    /// * `f` - called with the item's position and data.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_grid_item_clicked(&mut self, grid: &str, mut f: impl FnMut(i32, Value) + 'static) -> &mut Self {
        self.bind("setGridItemClickedCallback", grid, move |a| f(a.field(2).to_number() as i32, a.field(3)))
    }

    /// Runs a function when an entry of a list widget is selected.
    ///
    /// # Arguments
    /// * `list` - the list's name in the layout.
    /// * `f` - called with the game's arguments, including the selected entry.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_list_selection(&mut self, list: &str, mut f: impl FnMut(Value) + 'static) -> &mut Self {
        self.bind("setListSelectionCallback", list, move |a| f(a.clone()))
    }

    /// Runs a function when the GUI opens.
    ///
    /// # Arguments
    /// * `f` - called on each open.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_open(&mut self, mut f: impl FnMut() + 'static) -> &mut Self {
        let name = self.bind_handler(move |_| f());
        self.method::<()>("setOnOpenCallback", (name,));
        self
    }

    /// Runs a function when the GUI closes.
    ///
    /// # Arguments
    /// * `f` - called on each close.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_close(&mut self, f: impl FnMut() + 'static) -> &mut Self {
        self.record().user_on_close = Some(Box::new(f));
        self.hook_close();
        self
    }

    /// Removes the function on_close() set. A destroyOnClose GUI is still destroyed when it closes.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn clear_on_close(&mut self) -> &mut Self {
        let rec = self.record();
        rec.user_on_close = None;
        if !rec.destroy_on_close && rec.close_hooked {
            rec.close_hooked = false;
            self.method::<()>("clearOnCloseCallback", ());
        }
        self
    }

    /// Runs a function when an item of a grid changes, for example when the player moves an item.
    ///
    /// # Arguments
    /// * `grid` - the grid's name in the layout.
    /// * `f` - called with the game's arguments: the grid, the item's position and the item.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_grid_item_changed(&mut self, grid: &str, mut f: impl FnMut(Value) + 'static) -> &mut Self {
        self.bind("setGridItemChangedCallback", grid, move |a| f(a.clone()))
    }

    /// Runs a function when the mouse moves onto or off a grid item.
    ///
    /// # Arguments
    /// * `button` - the grid item's name in the layout.
    /// * `f` - called with the game's arguments.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_grid_mouse_focus(&mut self, button: &str, mut f: impl FnMut(Value) + 'static) -> &mut Self {
        self.bind("setGridMouseFocusCallback", button, move |a| f(a.clone()))
    }

    /// For the dress bot GUI: runs a function when the player unlocks a clothing item.
    ///
    /// # Arguments
    /// * `f` - called with the unlocked item's uuid.
    ///
    /// # Returns
    /// This GUI, so calls can be chained.
    pub fn on_dressbot_unlock(&mut self, mut f: impl FnMut(Uuid) + 'static) -> &mut Self {
        let name = self.bind_handler(move |a| f(a.get(1)));
        self.method::<()>("setDressbotUnlockCallback", (name,));
        self
    }

    fn record(&mut self) -> &'static mut GuiRecord {
        if self.record < 0 {
            self.track(false);
        }
        gui_records()[self.record as usize].as_mut().expect("atl: GUI record released")
    }
    fn track(&mut self, destroy_on_close: bool) {
        crate::callback::register_cleanup(release_guis_owned_by);
        let records = gui_records();
        records.push(Some(GuiRecord {
            gui: self.v.clone(),
            owner: crate::callback::current_self(),
            destroy_on_close,
            close_hooked: false,
            user_on_close: None,
            callbacks: Vec::new(),
        }));
        self.record = records.len() as i32 - 1;
        if destroy_on_close && !self.v.is_nil() {
            self.hook_close();
        }
    }
    fn hook_close(&mut self) {
        if self.record().close_hooked {
            return;
        }
        self.record().close_hooked = true;
        let index = self.record;
        let name = self.bind_handler(move |_| {
            let Some(Some(r)) = gui_records().get_mut(index as usize) else { return };
            if let Some(mut f) = r.user_on_close.take() {
                f();
                // Put it back unless the close handler replaced or released it.
                if let Some(Some(r)) = gui_records().get_mut(index as usize) {
                    if r.user_on_close.is_none() {
                        r.user_on_close = Some(f);
                    }
                }
            }
            if gui_records().get(index as usize).and_then(Option::as_ref).is_some_and(|r| r.destroy_on_close) {
                release_gui_record(index, false);
            }
        });
        self.method::<()>("setOnCloseCallback", (name,));
    }
    fn bind_handler(&mut self, f: impl FnMut(&Value) + 'static) -> String {
        let (id, name) = crate::callback::bind_callback(f);
        self.record().callbacks.push(id);
        name
    }
    fn bind(&mut self, setter: &str, widget: &str, f: impl FnMut(&Value) + 'static) -> &mut Self {
        let name = self.bind_handler(f);
        self.v.method::<()>(setter, (widget, name));
        self
    }
}

impl Gui {
    /// Shows the GUI.
    pub fn open(&self) {
        self.method("open", ())
    }

    /// Hides the GUI. A destroyOnClose GUI is destroyed.
    pub fn close(&self) {
        self.method("close", ())
    }

    /// Whether the GUI is open.
    ///
    /// # Returns
    /// True while it's open.
    pub fn is_active(&self) -> bool {
        self.method("isActive", ())
    }

    /// Sets a widget's text.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `text` - the text. "#{TAG}" localization tags are translated.
    pub fn set_text(&self, widget: &str, text: &str) {
        self.method("setText", (widget, text))
    }

    /// Shows or hides a widget.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `visible` - true to show it.
    pub fn set_visible(&self, widget: &str, visible: bool) {
        self.method("setVisible", (widget, visible))
    }

    /// Sets the image an image widget shows.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `image_path` - the image file's path.
    pub fn set_image(&self, widget: &str, image_path: &str) {
        self.method("setImage", (widget, image_path))
    }

    /// Sets a widget's color.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `c` - the widget's new color.
    pub fn set_color(&self, widget: &str, c: Color) {
        self.method("setColor", (widget, c))
    }

    /// Shows an item's inventory icon in a widget.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `item` - the item's uuid.
    pub fn set_icon_image(&self, widget: &str, item: Uuid) {
        self.method("setIconImage", (widget, item))
    }

    /// Shows a turning 3D preview of an item in a widget.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `item` - the item's uuid.
    pub fn set_mesh_preview(&self, widget: &str, item: Uuid) {
        self.method("setMeshPreview", (widget, item))
    }

    /// Shows a button as pressed or not, for toggle buttons.
    ///
    /// # Arguments
    /// * `widget` - the button's name in the layout.
    /// * `pressed` - true to show it pressed.
    pub fn set_button_state(&self, widget: &str, pressed: bool) {
        self.method("setButtonState", (widget, pressed))
    }

    /// Enables or disables a button. A disabled button is greyed out and can't be clicked.
    ///
    /// # Arguments
    /// * `widget` - the button's name in the layout.
    /// * `enabled` - true to enable it.
    pub fn set_button_enabled(&self, widget: &str, enabled: bool) {
        self.method("setButtonEnabled", (widget, enabled))
    }

    /// Sets a widget's visual state, as defined in its layout.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `state` - the state's number.
    pub fn set_widget_state(&self, widget: &str, state: i32) {
        self.method("setWidgetState", (widget, state))
    }

    /// Gives a widget keyboard focus, for example so the player can type in an edit box straight away.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    pub fn set_focus(&self, widget: &str) {
        self.method("setFocus", (widget,))
    }

    /// Passes data to a widget that displays it, such as a built-in GUI's custom widget.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `data` - the data, in the format the widget expects.
    pub fn set_data(&self, widget: &str, data: &Value) {
        self.method("setData", (widget, data))
    }

    /// Sets a slider's number of steps and its position.
    ///
    /// # Arguments
    /// * `slider` - the slider's name in the layout.
    /// * `range` - the number of steps.
    /// * `position` - the step it's at, from 0 to range - 1.
    pub fn set_slider_data(&self, slider: &str, range: i32, position: i32) {
        self.method("setSliderData", (slider, range, position))
    }

    /// Moves a slider.
    ///
    /// # Arguments
    /// * `slider` - the slider's name in the layout.
    /// * `position` - the step to move to.
    pub fn set_slider_position(&self, slider: &str, position: i32) {
        self.method("setSliderPosition", (slider, position))
    }

    /// Sets a slider's number of steps.
    ///
    /// # Arguments
    /// * `slider` - the slider's name in the layout.
    /// * `range` - the number of steps.
    pub fn set_slider_range(&self, slider: &str, range: i32) {
        self.method("setSliderRange", (slider, range))
    }

    /// Shows a container's items in a grid widget, which the player can then move items in and out of.
    ///
    /// # Arguments
    /// * `grid` - the grid's name in the layout.
    /// * `c` - the container to show; the grid gets one cell per slot.
    pub fn set_container(&self, grid: &str, c: &Container) {
        self.method("setContainer", (grid, c))
    }

    /// Sets how many cells a grid has.
    ///
    /// # Arguments
    /// * `grid` - the grid's name in the layout.
    /// * `size` - the number of cells.
    pub fn set_grid_size(&self, grid: &str, size: i32) {
        self.method("setGridSize", (grid, size))
    }

    /// Adds an item to the end of a grid.
    ///
    /// # Arguments
    /// * `grid` - the grid's name in the layout.
    /// * `item` - the item's data table.
    pub fn add_grid_item(&self, grid: &str, item: &Value) {
        self.method("addGridItem", (grid, item))
    }

    /// Replaces one item of a grid.
    ///
    /// # Arguments
    /// * `grid` - the grid's name in the layout.
    /// * `index` - the item's position in the grid.
    /// * `item` - the new item data table.
    pub fn set_grid_item(&self, grid: &str, index: i32, item: &Value) {
        self.method("setGridItem", (grid, index, item))
    }

    /// Removes every item from a grid.
    ///
    /// # Arguments
    /// * `grid` - the grid's name in the layout.
    pub fn clear_grid(&self, grid: &str) {
        self.method("clearGrid", (grid,))
    }

    /// Adds an entry to a list widget.
    ///
    /// # Arguments
    /// * `list` - the list's name in the layout.
    /// * `item` - the entry's text, which also names it.
    /// * `data` - any value to keep with the entry. Pass &Value::nil() for none.
    pub fn add_list_item(&self, list: &str, item: &str, data: &Value) {
        self.method("addListItem", (list, item, data))
    }

    /// Removes every entry from a list widget.
    ///
    /// # Arguments
    /// * `list` - the list's name in the layout.
    pub fn clear_list(&self, list: &str) {
        self.method("clearList", (list,))
    }

    /// Selects an entry of a list widget.
    ///
    /// # Arguments
    /// * `list` - the list's name in the layout.
    /// * `item` - the entry's name.
    pub fn set_selected_list_item(&self, list: &str, item: &str) {
        self.method("setSelectedListItem", (list, item))
    }

    /// Plays an effect defined on a widget, such as a flash or a sound.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `effect` - the effect's name.
    /// * `restart` - true to start it over if it's already playing.
    pub fn play_effect(&self, widget: &str, effect: &str, restart: bool) {
        self.method("playEffect", (widget, effect, restart))
    }

    /// Stops an effect on a widget.
    ///
    /// # Arguments
    /// * `widget` - the widget's name in the layout.
    /// * `effect` - the effect's name.
    /// * `immediate` - true to cut it off at once instead of letting it finish.
    pub fn stop_effect(&self, widget: &str, effect: &str, immediate: bool) {
        self.method("stopEffect", (widget, effect, immediate))
    }

    /// For world GUIs: places the GUI at a point in the world.
    ///
    /// # Arguments
    /// * `p` - the point to show the GUI at, in world space.
    pub fn set_world_position(&self, p: Vec3) {
        self.method("setWorldPosition", (p,))
    }

    /// For world GUIs: where the GUI is in the world.
    ///
    /// # Returns
    /// The position.
    pub fn world_position(&self) -> Vec3 {
        self.method("getWorldPosition", ())
    }

    /// For world GUIs: hides the GUI when something blocks the view of it.
    ///
    /// # Arguments
    /// * `required` - true to hide it when blocked.
    pub fn set_require_line_of_sight(&self, required: bool) {
        self.method("setRequireLineOfSight", (required,))
    }

    /// For world GUIs: how far away the GUI is still drawn.
    ///
    /// # Arguments
    /// * `d` - the distance, in meters.
    pub fn set_max_render_distance(&self, d: f64) {
        self.method("setMaxRenderDistance", (d,))
    }

    /// For world GUIs: over how much distance the GUI fades out near its maximum distance.
    ///
    /// # Arguments
    /// * `range` - the distance, in meters.
    pub fn set_fade_range(&self, range: f64) {
        self.method("setFadeRange", (range,))
    }

    /// Sets the effects played when the GUI opens and closes.
    ///
    /// # Arguments
    /// * `open_effect` - the effect played on open.
    /// * `close_effect` - the effect played on close.
    pub fn set_open_close_effect(&self, open_effect: &str, close_effect: &str) {
        self.method("setOpenCloseEffect", (open_effect, close_effect))
    }

    /// Selects an option of a drop-down.
    ///
    /// # Arguments
    /// * `drop_down` - the drop-down's name in the layout.
    /// * `item` - the option to select.
    pub fn set_selected_drop_down_item(&self, drop_down: &str, item: &str) {
        self.method("setSelectedDropDownItem", (drop_down, item))
    }

    /// Limits how far a slider can be moved, without changing its number of steps.
    ///
    /// # Arguments
    /// * `slider` - the slider's name in the layout.
    /// * `limit` - the highest step it can reach.
    pub fn set_slider_range_limit(&self, slider: &str, limit: i32) {
        self.method("setSliderRangeLimit", (slider, limit))
    }

    /// Shows an item icon from an icon atlas. Get the three names from gui::item_icon().
    ///
    /// # Arguments
    /// * `image_box` - the image widget's name in the layout.
    /// * `resource` - the icon atlas.
    /// * `group` - the icon's group in the atlas.
    /// * `name` - the icon's name.
    pub fn set_item_icon(&self, image_box: &str, resource: &str, group: &str, name: &str) {
        self.method("setItemIcon", (image_box, resource, group, name))
    }

    /// Adds the items listed in a JSON file to a grid.
    ///
    /// # Arguments
    /// * `grid` - the grid's name in the layout.
    /// * `json_path` - the JSON file's path.
    /// * `additional_data` - extra data added to every item. Pass &Value::nil() for none.
    pub fn add_grid_items_from_file(&self, grid: &str, json_path: &str, additional_data: &Value) {
        self.method("addGridItemsFromFile", (grid, json_path, additional_data))
    }

    /// Shows the items of several containers in one grid.
    ///
    /// # Arguments
    /// * `grid` - the grid's name in the layout.
    /// * `containers` - the containers, in order.
    pub fn set_containers(&self, grid: &str, containers: &[Container]) {
        self.method("setContainers", (grid, containers))
    }

    /// Plays an effect on one item of a grid.
    ///
    /// # Arguments
    /// * `grid` - the grid's name in the layout.
    /// * `index` - the item's position.
    /// * `effect` - the effect's name.
    /// * `restart` - true to start it over if it's already playing.
    pub fn play_grid_effect(&self, grid: &str, index: i32, effect: &str, restart: bool) {
        self.method("playGridEffect", (grid, index, effect, restart))
    }

    /// Stops an effect on one item of a grid.
    ///
    /// # Arguments
    /// * `grid` - the grid's name in the layout.
    /// * `index` - the item's position.
    /// * `effect` - the effect's name.
    pub fn stop_grid_effect(&self, grid: &str, index: i32, effect: &str) {
        self.method("stopGridEffect", (grid, index, effect))
    }

    /// For the Survival HUD: shows that the player picked up items.
    ///
    /// # Arguments
    /// * `item` - the item's uuid.
    /// * `amount` - how many.
    pub fn add_to_pickup_display(&self, item: Uuid, amount: i32) {
        self.method("addToPickupDisplay", (item, amount))
    }

    /// For the Survival HUD: shows that items left the player's inventory.
    ///
    /// # Arguments
    /// * `item` - the item's uuid.
    /// * `amount` - how many.
    pub fn remove_from_pickup_display(&self, item: Uuid, amount: i32) {
        self.method("removeFromPickupDisplay", (item, amount))
    }

    /// For the compass HUD: adds an icon to the compass.
    ///
    /// # Arguments
    /// * `icon` - a name for the icon, used by the other compass functions.
    /// * `image` - the icon's image. Pass None for the default.
    /// * `show_distance` - true to show the distance to it.
    /// * `width` - the icon's width, in pixels. Pass None for the default.
    /// * `height` - the icon's height, in pixels. Pass None for the default.
    pub fn compass_add_icon(&self, icon: &str, image: Option<String>, show_distance: bool, width: Option<i32>, height: Option<i32>) {
        self.method("compassAddIcon", (icon, image, show_distance, width, height))
    }

    /// For the compass HUD: removes an icon.
    ///
    /// # Arguments
    /// * `icon` - the icon's name.
    pub fn compass_remove_icon(&self, icon: &str) {
        self.method("compassRemoveIcon", (icon,))
    }

    /// For the compass HUD: points an icon at a place in the world.
    ///
    /// # Arguments
    /// * `icon` - the icon's name.
    /// * `position` - the place to point at.
    /// * `world` - the place's world. Pass &World::default() for the current world.
    pub fn compass_set_icon_world_position(&self, icon: &str, position: Vec3, world: &World) {
        self.method("compassSetIconWorldPosition", (icon, position, world))
    }

    /// For the compass HUD: whether an icon merges with icons close to it.
    ///
    /// # Arguments
    /// * `icon` - the icon's name.
    /// * `stacking` - true to let it merge.
    pub fn compass_set_icon_stacking(&self, icon: &str, stacking: bool) {
        self.method("compassSetIconStacking", (icon, stacking))
    }

    /// For the compass HUD: plays a ping effect on an icon to draw attention to it.
    ///
    /// # Arguments
    /// * `icon` - the icon's name.
    /// * `effect` - the effect's name.
    /// * `color` - the ping's color. Pass None for the default.
    pub fn compass_ping_marker(&self, icon: &str, effect: &str, color: Option<Color>) {
        self.method("compassPingMarker", (icon, effect, color))
    }

    /// For the quest tracker HUD: removes a quest.
    ///
    /// # Arguments
    /// * `name` - the quest's name.
    pub fn untrack_quest(&self, name: &str) {
        self.method("untrackQuest", (name,))
    }
}
pub mod gui {
    use super::*;

    /// Writes a message in the chat. Color tags such as "#ff0000" color the text after them.
    ///
    /// # Arguments
    /// * `message` - the message.
    pub fn chat(message: &str) {
        global!("sm.gui.chatMessage").call((message,))
    }

    /// Shows large text in the middle of the screen.
    ///
    /// # Arguments
    /// * `text` - the text.
    /// * `seconds` - how long it stays.
    /// * `queued` - true to wait until other alerts have finished.
    pub fn alert(text: &str, seconds: f64, queued: bool) {
        global!("sm.gui.displayAlertText").call((text, seconds, queued))
    }

    /// The key bound to an input action, formatted for interaction text.
    ///
    /// # Arguments
    /// * `action` - the action, such as "Use" or "Tinker".
    /// * `colored` - true to color the key's name.
    ///
    /// # Returns
    /// The key's name, such as "E".
    pub fn key_binding(action: &str, colored: bool) -> String {
        global!("sm.gui.getKeyBinding").call((action, colored))
    }

    /// Sets the interaction text from raw parts, alternating text and key bindings.
    ///
    /// # Arguments
    /// * `text1` - the first text.
    /// * `binding1` - the first key binding. Pass "" for none.
    /// * `text2` - the second text.
    /// * `binding2` - the second key binding.
    /// * `text3` - the third text.
    pub fn set_interaction_text(text1: &str, binding1: &str, text2: &str, binding2: &str, text3: &str) {
        global!("sm.gui.setInteractionText").call((text1, binding1, text2, binding2, text3))
    }

    /// Sets the interaction text shown when looking at something: `gui::interaction("Use", "Toggle")`
    /// shows "[E] Toggle". Call it from client_can_interact().
    ///
    /// # Arguments
    /// * `action` - the input action whose key to show.
    /// * `label` - what pressing it does.
    pub fn interaction(action: &str, label: &str) {
        global!("sm.gui.setInteractionText").call::<()>(("", key_binding(action, true), label))
    }

    macro_rules! builtin_guis {
        ($($fn:ident = $lua:literal),* $(,)?) => {$(
            #[doc = concat!("[client] Opens one of the game's built-in GUIs (`sm.gui.", $lua, "`).")]
            #[doc = ""]
            #[doc = "# Arguments"]
            #[doc = "* `destroy_on_close` - true to destroy the GUI when it closes."]
            #[doc = ""]
            #[doc = "# Returns"]
            #[doc = "The GUI, cleaned up with this script."]
            pub fn $fn(destroy_on_close: bool) -> Gui {
                Gui::adopt(global!(concat!("sm.gui.", $lua)).call((destroy_on_close,)), destroy_on_close)
            }
        )*};
    }
    builtin_guis! {
        create_ammunition_container_gui = "createAmmunitionContainerGui",
        create_battery_container_gui = "createBatteryContainerGui",
        create_challenge_hud_gui = "createChallengeHUDGui",
        create_challenge_message_gui = "createChallengeMessageGui",
        create_character_customization_gui = "createCharacterCustomizationGui",
        create_chemical_container_gui = "createChemicalContainerGui",
        create_compass_hud_gui = "createCompassHudGui",
        create_container_gui = "createContainerGui",
        create_craft_bot_gui = "createCraftBotGui",
        create_dress_bot_gui = "createDressBotGui",
        create_engine_gui = "createEngineGui",
        create_fertilizer_container_gui = "createFertilizerContainerGui",
        create_gas_container_gui = "createGasContainerGui",
        create_glowstick_container_gui = "createGlowstickContainerGui",
        create_hideout_gui = "createHideoutGui",
        create_logbook_gui = "createLogbookGui",
        create_mechanic_station_gui = "createMechanicStationGui",
        create_mininghub_dispenser_gui = "createMininghubDispenserGui",
        create_name_tag_gui = "createNameTagGui",
        create_ore_crusher_container_gui = "createOreCrusherContainerGui",
        create_portable_crafter_gui = "createPortableCrafterGui",
        create_prospector_container_gui = "createProspectorContainerGui",
        create_quest_tracker_gui = "createQuestTrackerGui",
        create_refinery_container_gui = "createRefineryContainerGui",
        create_sawbot_gui = "createSawbotGui",
        create_seat_gui = "createSeatGui",
        create_seat_upgrade_gui = "createSeatUpgradeGui",
        create_seed_container_gui = "createSeedContainerGui",
        create_steering_bearing_gui = "createSteeringBearingGui",
        create_survival_hud_gui = "createSurvivalHudGui",
        create_water_container_gui = "createWaterContainerGui",
        create_workbench_gui = "createWorkbenchGui",
    }

    /// [client] A size, in pixels or in 720p GUI units depending on the function.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Size {
        pub width: f64,
        pub height: f64,
    }
    fn to_size(r: &[Value]) -> Size {
        Size {
            width: r.first().map_or(0.0, |v| v.to_number()),
            height: r.get(1).map_or(0.0, |v| v.to_number()),
        }
    }

    /// [client] The size of the game window.
    ///
    /// # Returns
    /// The width and height, in pixels.
    pub fn screen_size() -> Size {
        to_size(&global!("sm.gui.getScreenSize").call_all(()))
    }

    /// [client] How much space some text takes up when drawn.
    ///
    /// # Arguments
    /// * `text` - the text to measure, with any color tags in it.
    /// * `font` - the font's name.
    /// * `align` - the text's alignment, such as "Left" or "Center".
    /// * `max_width` - wrap the text at this width. Pass None for no wrapping.
    /// * `replace_tags` - true to translate "#{TAG}" localization tags first.
    ///
    /// # Returns
    /// The size, in 720p GUI units.
    pub fn compute_text_size(text: &str, font: &str, align: &str, max_width: Option<f64>, replace_tags: bool) -> Size {
        to_size(&global!("sm.gui.computeTextSize").call_all((text, font, align, max_width, replace_tags)))
    }

    /// Where an item's icon is: its atlas (`resource`), group and name, for Gui::set_item_icon().
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct ItemIcon {
        pub resource: String,
        pub group: String,
        pub name: String,
    }

    /// Looks up where an item's icon is.
    ///
    /// # Arguments
    /// * `item` - the item's uuid.
    ///
    /// # Returns
    /// The icon's atlas, group and name, or empty fields if the item has no icon.
    pub fn item_icon(item: Uuid) -> ItemIcon {
        let t: Value = global!("sm.gui.getItemIconFromUuid").call((item,));
        if t.is_nil() {
            return ItemIcon::default();
        }
        ItemIcon { resource: t.get("itemResource"), group: t.get("group"), name: t.get("name") }
    }

    /// [client] Runs a function when the game shows a notification popup.
    ///
    /// # Arguments
    /// * `f` - called with the game's arguments for the message.
    pub fn on_display_message(mut f: impl FnMut(Value) + 'static) {
        global!("sm.gui.bindDisplayMessageCallback").call::<()>((bind_callback(move |a: &Value| f(a.clone())),))
    }

    /// [client] Runs a function when a button in the garage import menu is pressed.
    ///
    /// # Arguments
    /// * `f` - called with the game's arguments.
    pub fn on_garage_button(mut f: impl FnMut(Value) + 'static) {
        global!("sm.gui.setGarageButtonCallback").call::<()>((bind_callback(move |a: &Value| f(a.clone())),))
    }

    /// [client] Runs a function when importing a creation in the garage fails.
    ///
    /// # Arguments
    /// * `f` - called with the game's arguments, including the error.
    pub fn on_garage_error(mut f: impl FnMut(Value) + 'static) {
        global!("sm.gui.setGarageErrorCallback").call::<()>((bind_callback(move |a: &Value| f(a.clone())),))
    }

    /// [client] The language the game is set to.
    ///
    /// # Returns
    /// The language's name, such as "English".
    pub fn current_language() -> String {
        global!("sm.gui.getCurrentLanguage").call(())
    }

    /// [client] Replaces "#{TAG}" localization tags in text with the current language's words.
    ///
    /// # Arguments
    /// * `text` - the text with tags.
    ///
    /// # Returns
    /// The translated text.
    pub fn translate(text: &str) -> String {
        global!("sm.gui.translateLocalizationTags").call((text,))
    }

    /// Turns a number of game ticks into a clock time.
    ///
    /// # Arguments
    /// * `ticks` - the number of ticks (40 per second).
    ///
    /// # Returns
    /// The time as "HH:MM:SS".
    pub fn ticks_to_time_string(ticks: i32) -> String {
        global!("sm.gui.ticksToTimeString").call((ticks,))
    }

    /// [client] Whether any GUI is open.
    ///
    /// # Returns
    /// True while a GUI is open.
    pub fn has_active_gui() -> bool {
        global!("sm.gui.hasActiveGui").call(())
    }

    /// [client] Hides or shows the whole HUD.
    ///
    /// # Arguments
    /// * `hide` - true to hide it.
    pub fn hide_gui(hide: bool) {
        global!("sm.gui.hideGui").call((hide,))
    }

    /// [client] Hides or shows the hotbar.
    ///
    /// # Arguments
    /// * `hide` - true to hide it.
    pub fn hide_hotbar(hide: bool) {
        global!("sm.gui.hideHotbar").call((hide,))
    }

    /// [client] Stops the player from opening the pause menu, for example during a cutscene.
    ///
    /// # Arguments
    /// * `block` - true to block it.
    pub fn block_in_game_menu(block: bool) {
        global!("sm.gui.blockInGameMenu").call((block,))
    }

    /// [client] Fills the circle around the crosshair, as when holding the interact key on something.
    ///
    /// # Arguments
    /// * `fraction` - how full it is, from 0 to 1.
    pub fn set_progress_fraction(fraction: f64) {
        global!("sm.gui.setProgressFraction").call((fraction,))
    }

    /// [client] Shows text above a character's head. Only visible in dev mode.
    ///
    /// # Arguments
    /// * `c` - the character.
    /// * `text` - the text to show above the head.
    /// * `clear` - true to replace the text already shown, false to add to it.
    pub fn set_character_debug_text(c: &Character, text: &str, clear: bool) {
        global!("sm.gui.setCharacterDebugText").call((c, text, clear))
    }

    /// [client] Fades the screen to black.
    ///
    /// # Arguments
    /// * `duration` - how long the fade takes, in seconds.
    /// * `timeout` - how long it stays black before fading back by itself, in seconds.
    pub fn start_fade_to_black(duration: f64, timeout: f64) {
        global!("sm.gui.startFadeToBlack").call((duration, timeout))
    }

    /// [client] Fades to black, waits until the world around the player has loaded, then fades back in.
    ///
    /// # Arguments
    /// * `duration` - how long each fade takes, in seconds.
    /// * `timeout` - the longest it waits, in seconds.
    pub fn start_fade_to_black_wait_for_world(duration: f64, timeout: f64) {
        global!("sm.gui.startFadeToBlackWaitForWorld").call((duration, timeout))
    }

    /// [client] Fades the screen back in from black.
    ///
    /// # Arguments
    /// * `duration` - how long the fade takes, in seconds.
    /// * `force` - true to fade back even if the game is still loading.
    pub fn end_fade_to_black(duration: f64, force: bool) {
        global!("sm.gui.endFadeToBlack").call((duration, force))
    }

    /// [client] Leaves the game and goes back to the main menu.
    pub fn exit_to_menu() {
        global!("sm.gui.exitToMenu").call(())
    }

    /// [client] Opens the garage's menu for importing a creation.
    pub fn open_garage_import_gui() {
        global!("sm.gui.openGarageImportGui").call(())
    }

    /// [client] Sets the container the garage import menu takes materials from.
    ///
    /// # Arguments
    /// * `c` - the container to take materials from, such as the player's inventory or a chest.
    pub fn set_garage_import_gui_storage(c: &Container) {
        global!("sm.gui.setGarageImportGuiStorage").call((c,))
    }
}

