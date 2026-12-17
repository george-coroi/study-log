// The one copy of the app's data, the page's own passing state, saving, and the toast and confirm sheet.
use crate::dom::*;
use crate::model::*;
use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashSet;
use wasm_bindgen::{JsCast, JsValue};

/// A global for a single-threaded page (WebAssembly here has no threads).
pub struct G<T>(RefCell<Option<T>>);
unsafe impl<T> Sync for G<T> {}
impl<T> G<T> {
    pub const fn new() -> Self { G(RefCell::new(None)) }
    pub fn put(&self, v: Option<T>) { *self.0.borrow_mut() = v; }
    pub fn take(&self) -> Option<T> { self.0.borrow_mut().take() }
    pub fn cloned(&self) -> Option<T> where T: Clone { self.0.borrow().clone() }
    pub fn get(&'static self) -> Ref<'static, T> { Ref::map(self.0.borrow(), |o| o.as_ref().expect("not ready")) }
    pub fn get_mut(&'static self) -> RefMut<'static, T> { RefMut::map(self.0.borrow_mut(), |o| o.as_mut().expect("not ready")) }
}

pub static S: G<State> = G::new();
pub fn st() -> Ref<'static, State> { S.get() }
pub fn sm<R>(f: impl FnOnce(&mut State) -> R) -> R { f(&mut S.get_mut()) }

pub enum SlotEdit { Old(String), New(Slot) }
/// What the page remembers while it is open but never saves.
pub struct Local {
    pub intro_until: f64,
    pub wiped: bool,
    pub toast_timer: f64,
    pub edit_mode: bool,
    pub collapsed: HashSet<String>,
    pub focus_key: Option<String>,
    pub grade_edit: Option<String>,
    pub day: String,
    pub tt_scrolled: bool,
    pub build_opened: bool,
    pub slot: Option<SlotEdit>,
    pub new_habit_days: Vec<i64>,
    pub reduce_motion: bool,
    pub tiles_lit: String,
}
pub static L: G<Local> = G::new();
pub fn lm<R>(f: impl FnOnce(&mut Local) -> R) -> R { f(&mut L.get_mut()) }

pub fn storage() -> Option<web_sys::Storage> { win().local_storage().ok().flatten() }

pub fn persist() {
    if lm(|l| l.wiped) { return; }   // signed out or deleted: nothing may be written back while the page reloads
    let json = serde_json::to_string(&*st()).unwrap();
    let ok = storage().map(|s| s.set_item(KEY, &json).is_ok()).unwrap_or(false);
    hide(&by_id("storage-warn"), ok);
    cloud_changed();
}
fn cloud_changed() {
    let w: JsValue = win().into();
    let Ok(c) = js_sys::Reflect::get(&w, &"studyLogCloud".into()) else { return };
    if !c.is_object() { return; }
    if let Ok(f) = js_sys::Reflect::get(&c, &"changed".into()) {
        if let Some(f) = f.dyn_ref::<js_sys::Function>() { let _ = f.call0(&c); }
    }
}

/* ---------- toast and confirm sheet ---------- */
static UNDO: G<Box<dyn FnOnce()>> = G::new();
static SHEET_FN: G<Box<dyn FnOnce()>> = G::new();
pub fn toast(msg: &str) { show_toast(msg, None); }
pub fn toast_undo(msg: &str, undo: impl FnOnce() + 'static) { show_toast(msg, Some(Box::new(undo))); }
fn show_toast(msg: &str, undo: Option<Box<dyn FnOnce()>>) {
    set_text(&by_id("toast-msg"), msg);
    hide(&by_id("toast-undo"), undo.is_none());
    UNDO.put(undo);
    hide(&by_id("toast"), false);
    clear_timeout(lm(|l| l.toast_timer));
    let id = timeout(4000, || hide(&by_id("toast"), true));
    lm(|l| l.toast_timer = id);
}
pub fn confirm_sheet(title: &str, body: &str, ok: &str, f: impl FnOnce() + 'static) { confirm_sheet_hold(title, body, ok, false, f); }
/// `hold`: the action cannot be undone, so the button has to be held down (motion.js runs the hold and fires "hold").
/// Without motion.js the button stays an ordinary click.
pub fn confirm_sheet_hold(title: &str, body: &str, ok: &str, hold: bool, f: impl FnOnce() + 'static) {
    let hold = hold && js_sys::Reflect::get(&win(), &"orbitMotion".into()).map(|v| v.is_truthy()).unwrap_or(false);
    let b = by_id("sheet-ok");
    set_text(&by_id("sheet-title"), title);
    set_text(&by_id("sheet-body"), body);
    set_text(&b, &if hold { format!("Hold to {}", ok.to_lowercase()) } else { ok.to_string() });
    let _ = b.toggle_attribute_with_force("data-hold", hold);
    SHEET_FN.put(Some(Box::new(f)));
    let _ = dlg("sheet").show_modal();
}
pub fn bind_sheets() {
    on_id("toast-undo", "click", |_| {
        clear_timeout(lm(|l| l.toast_timer));
        hide(&by_id("toast"), true);
        if let Some(f) = UNDO.take() { f(); }
    });
    let ok = || { let f = SHEET_FN.take(); dlg("sheet").close(); if let Some(f) = f { f(); } };
    on_id("sheet-ok", "click", move |_| if !by_id("sheet-ok").has_attribute("data-hold") { ok() });
    on_id("sheet-ok", "hold", move |_| ok());
    on_id("sheet-cancel", "click", |_| { SHEET_FN.put(None); dlg("sheet").close(); });
    on_id("sheet-close", "click", |_| { SHEET_FN.put(None); dlg("sheet").close(); });
    on_id("sheet", "cancel", |_| SHEET_FN.put(None));
}

/// Remove an item from a list and offer Undo. `get` finds the live list (key: which module, for topics).
pub type ListFn<T> = for<'a> fn(&'a mut State, &str) -> Option<&'a mut Vec<T>>;
pub fn remove_with_undo<T: Clone + HasId + 'static>(get: ListFn<T>, key: &str, id: &str, msg: &str, after: fn()) {
    let removed = sm(|s| { let a = get(s, key)?; let i = a.iter().position(|x| x.id() == id)?; Some((i, a.remove(i))) });
    let Some((i, item)) = removed else { return };
    persist();
    after();
    let key = key.to_string();
    toast_undo(msg, move || {
        sm(|s| if let Some(a) = get(s, &key) { let at = i.min(a.len()); a.insert(at, item); });
        persist();
        after();
    });
}
pub fn fill_bar(e: web_sys::Element) -> web_sys::Element {
    if crate::util::now_ms() < lm(|l| l.intro_until) { let c = e.class_name(); e.set_class_name(&if c.is_empty() { "fill".into() } else { format!("{c} fill") }); }
    e
}
