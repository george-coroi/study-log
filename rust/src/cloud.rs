// Google sign-in and cloud save. Firebase only comes as a JavaScript library, so this loads it from Google and calls it;
// everything else (when to save, which copy wins, signing out and deleting) is here. Does nothing until
// firebase-config.js is filled in, so the app still works on its own, saving in the browser. One document per person:
// users/<uid>. (cloud.js is the same for the JavaScript build.)
use crate::dom::*;
use crate::js::{self, call, get, s};
use crate::state::*;
use js_sys::Promise;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

const BASE: &str = "https://www.gstatic.com/firebasejs/10.12.2/";
#[derive(Default)]
struct Cloud { user: Option<JsValue>, db: JsValue, auth: JsValue, timer: f64, applying: bool, leaving: bool, last_sent: String }
thread_local! { static C: RefCell<Option<Cloud>> = const { RefCell::new(None) }; }
fn with<R>(f: impl FnOnce(&mut Cloud) -> R) -> Option<R> { C.with(|c| c.borrow_mut().as_mut().map(f)) }
fn user() -> Option<JsValue> { with(|c| c.user.clone()).flatten() }
fn uid(u: &JsValue) -> String { get(u, "uid").as_string().unwrap_or_default() }
fn ts_key(uid: &str) -> String { format!("study-log-cloud-ts-{uid}") }
fn note(msg: &str) { set_text(&by_id("account-note"), msg); }
fn data() -> String { crate::settings::data_json(false) }
fn doc_ref(u: &JsValue) -> JsValue {
    let db = with(|c| c.db.clone()).unwrap_or(JsValue::UNDEFINED);
    call(&call(&db, "collection", &[s("users")]), "doc", &[s(&uid(u))])
}
fn provider() -> JsValue { js::construct(&get(&get(&win(), "firebase"), "auth"), "GoogleAuthProvider", &[]) }

/// After every save: send it up two seconds after the last change.
pub fn changed() {
    let go = with(|c| c.user.is_some() && !c.applying && !c.leaving).unwrap_or(false);
    if !go { return; }
    let id = timeout(2000, || { let _ = upload(); });
    with(|c| { clear_timeout(c.timer); c.timer = id; });
}

fn upload() -> Promise {
    let Some(u) = user() else { return Promise::resolve(&JsValue::UNDEFINED) };
    if with(|c| c.leaving).unwrap_or(true) { return Promise::resolve(&JsValue::UNDEFINED); }
    let json = data();
    if with(|c| c.last_sent == json).unwrap_or(false) { return Promise::resolve(&JsValue::UNDEFINED); }
    let now = js_sys::Date::now();
    with(|c| c.timer = 0.0);
    let key = ts_key(&uid(&u));
    let sent = js::promise(call(&doc_ref(&u), "set", &[js::obj(&[("data", s(&json)), ("updatedAt", now.into())])]));
    js::then(&sent, move |_| {
        with(|c| c.last_sent = json);
        if let Some(st) = storage() { let _ = st.set_item(&key, &now.to_string()); }
    }, |_| note("Could not save to your account just now. It is still saved on this device."))
}

fn pull() -> Promise {
    let Some(u) = user() else { return Promise::resolve(&JsValue::UNDEFINED) };
    let key = ts_key(&uid(&u));
    js::chain(&js::promise(call(&doc_ref(&u), "get", &[])), move |snap| {
        let remote = if get(&snap, "exists").is_truthy() { call(&snap, "data", &[]) } else { JsValue::NULL };
        let local: f64 = storage().and_then(|st| st.get_item(&key).ok().flatten()).and_then(|v| v.parse().ok()).unwrap_or(0.0);
        let at = get(&remote, "updatedAt").as_f64().unwrap_or(0.0);
        if remote.is_object() && at > local {
            let txt = get(&remote, "data").as_string().unwrap_or_default();
            with(|c| c.applying = true);
            if let Ok(v) = serde_json::from_str(&txt) { crate::shell::apply_data(v); }
            with(|c| { c.applying = false; c.last_sent = txt; });
            if let Some(st) = storage() { let _ = st.set_item(&key, &at.to_string()); }
            JsValue::UNDEFINED
        } else {
            with(|c| c.last_sent.clear());
            upload().into()
        }
    })
}

/// Clear this device and start again signed out. The wipe also blocks later saves, so nothing is written back on the
/// way out. The sync time goes too: kept, it would make the next sign-in here treat the empty device as newer and
/// upload it over the account.
fn wipe_and_reload(uid: &str) {
    with(|c| { c.leaving = true; clear_timeout(c.timer); });
    if let Some(st) = storage() { let _ = st.remove_item(&ts_key(uid)); }
    crate::shell::wipe();
    let _ = win().location().reload();
}

fn show() {
    let u = user();
    hide(&by_id("sign-in"), u.is_some());
    hide(&by_id("sign-out"), u.is_none());
    if let Some(d) = opt_id("delete-account") { hide(&d, u.is_none()); }
    note(&match &u {
        Some(u) => format!("Signed in as {}. Your study log is saved to your account and only you can read it.",
            get(u, "email").as_string().filter(|e| !e.is_empty()).or_else(|| get(u, "displayName").as_string()).unwrap_or_default()),
        None => "Sign in with Google to keep your study log on every device. Only you can read it.".into(),
    });
}

fn script(src: &str) -> Promise {
    let src = src.to_string();
    Promise::new(&mut |ok, fail| {
        let e = el("script");
        let _ = e.set_attribute("src", &src);
        js::set(&e, "onload", &ok);
        js::set(&e, "onerror", &fail);
        if let Some(h) = doc().head() { let _ = h.append_child(&e); }
    })
}

pub fn start() {
    let cfg = get(&win(), "FIREBASE_CONFIG");
    let Some(bx) = opt_id("account") else { return };
    if !get(&cfg, "apiKey").is_truthy() || win().location().protocol().ok().as_deref() == Some("file:") { return; }
    hide(&bx, false);
    C.with(|c| *c.borrow_mut() = Some(Cloud::default()));
    // Coming back to this tab (or opening it on another device): fetch anything newer, unless a change here is still waiting to be saved.
    on(&doc(), "visibilitychange", |_| {
        let go = !doc().hidden() && with(|c| c.user.is_some() && c.timer == 0.0 && !c.leaving).unwrap_or(false);
        if go { let _ = js::catch(&pull(), |_| {}); }
    });
    let core = script(&format!("{BASE}firebase-app-compat.js"));
    let rest = js::chain(&core, |_| Promise::all(&js_sys::Array::of2(
        &script(&format!("{BASE}firebase-auth-compat.js")), &script(&format!("{BASE}firebase-firestore-compat.js")))).into());
    let _ = js::then(&rest, move |_| ready(&cfg), move |_| hide(&by_id("account"), true));   // offline or blocked: carry on without accounts
}

fn ready(cfg: &JsValue) {
    let fb = get(&win(), "firebase");
    call(&fb, "initializeApp", &[cfg.clone()]);
    let (auth, db) = (call(&fb, "auth", &[]), call(&fb, "firestore", &[]));
    if !auth.is_object() || !db.is_object() { hide(&by_id("account"), true); return; }   // the scripts came back empty or broken
    with(|c| { c.auth = auth.clone(); c.db = db; });
    let changed_user = Closure::<dyn FnMut(JsValue)>::new(|u: JsValue| {
        let u = if u.is_object() { Some(u) } else { None };
        let signed_in = u.is_some();
        with(|c| c.user = u);
        show();
        if signed_in { let _ = js::catch(&pull(), |_| note("Could not reach your account. Working from this device.")); }
    }).into_js_value();
    call(&auth, "onAuthStateChanged", &[changed_user]);

    let a = auth.clone();
    on_id("sign-in", "click", move |_| {
        let p = js::promise(call(&a, "signInWithPopup", &[provider()]));
        let _ = js::catch(&p, |_| note("Sign-in did not finish. Try again."));
    });
    let a = auth.clone();
    on_id("sign-out", "click", move |_| {
        let id = user().map(|u| uid(&u)).unwrap_or_default();
        with(|c| clear_timeout(c.timer));
        let a = a.clone();
        let out = js::chain(&upload(), move |_| {
            if with(|c| c.last_sent != data()).unwrap_or(true) {
                note("Not signed out: your latest changes have not reached your account yet. Check your connection and try again.");
                return js::rejected("unsaved");
            }
            // Wipe this device so the next person on a shared computer starts clean; the data stays in the account.
            with(|c| c.leaving = true);
            call(&a, "signOut", &[])
        });
        let _ = js::then(&out, move |_| wipe_and_reload(&id), |_| {});
    });
    // Delete the saved study log from the account, then the sign-in itself, then this device's copy.
    if let Some(del) = opt_id("delete-account") {
        on(&del, "click", move |_| {
            if user().is_none() { return; }
            let auth = auth.clone();
            confirm_sheet_hold("Delete your account data?",
                "This deletes the study log saved in your Google account and clears it from this device. It cannot be undone. Download a backup first if you want to keep a copy. Other devices keep their own copy until you sign out there.",
                "Delete everything", true, move || delete_all(auth));   // cannot be undone, so the button has to be held
        });
    }
}

fn delete_all(auth: JsValue) {
    let Some(u) = user() else { return };
    with(|c| { c.leaving = true; clear_timeout(c.timer); });
    note("Deleting your account data...");
    let id = uid(&u);
    let gone = js::chain(&js::promise(call(&doc_ref(&u), "delete", &[])), move |_| {
        let u2 = u.clone();
        let del = js::promise(call(&u, "delete", &[]));
        let del = js::recover(&del, move |e: JsValue| -> JsValue {
            if get(&e, "code").as_string().as_deref() != Some("auth/requires-recent-login") { return js::rejected("failed"); }
            let u3 = u2.clone();
            js::chain(&js::promise(call(&u2, "reauthenticateWithPopup", &[provider()])), move |_| call(&u3, "delete", &[])).into()
        });
        let auth = auth.clone();
        js::recover(&del, move |_| call(&auth, "signOut", &[])).into()   // the saved data is already gone; just sign out
    });
    let _ = js::then(&gone, move |_| wipe_and_reload(&id), |_| {
        with(|c| c.leaving = false);
        changed();   // anything waiting to be saved goes up again
        note("Could not delete your account data just now. Nothing was removed. Check your connection and try again.");
    });
}
