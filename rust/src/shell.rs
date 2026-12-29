// Theme, sidebar and views; keyboard shortcuts; start-up; and the calls other scripts can make.
use crate::prelude::*;
use js_sys::{Function, Reflect};

const PALETTES: [(&str, &str, &str); 5] = [("night", "Night", "#6E9BFF"), ("sakura", "Sakura", "#FF8FB8"), ("mint", "Mint", "#2ED6A0"), ("ember", "Ember", "#FFA14A"), ("sunset", "Sunset", "#FF7A1F")];

#[wasm_bindgen]
extern "C" {
}

/// Minimal look: no pixel art, no animal background. Swiss sits on top of it.
pub fn is_min() -> bool { matches!(st().u("look"), "minimal" | "swiss") }
pub fn apply_theme() {
    let (theme, pal, look) = { let s = st(); (s.u("theme").to_string(), s.u("palette").to_string(), s.u("look").to_string()) };
    set_root_attr("data-theme", if theme == "light" || theme == "dark" { Some(&theme) } else { None });
    let known = PALETTES.iter().any(|p| p.0 == pal);
    set_root_attr("data-palette", if known && pal != "night" { Some(&pal) } else { None });
    set_root_attr("data-look", if is_min() { Some("minimal") } else { None });
    set_root_attr("data-skin", if look == "swiss" { Some(&look) } else { None });
}
/// Background animals run in a separate page (ascii-animals.html) shown behind the app.
pub fn apply_critters() {
    let k = st().u("animals").to_string();
    let f = by_id("critters");
    if is_min() { hide(&f, true); let _ = f.remove_attribute("src"); return; }
    hide(&f, k == "off");
    if k != "off" { let _ = f.set_attribute("src", &format!("ascii-animals.html?bg#{k}")); }
}
/// Screens too narrow or too short for the full sidebar (a tablet upright, a phone on its side) get the icon rail.
const RAIL: &str = "(min-width: 721px) and (max-width: 900px), (min-width: 721px) and (max-height: 560px)";
fn apply_sidebar() {
    let c = st().u("collapsed") == "1" || media(RAIL);
    toggle_class(&by_id("app"), "collapsed", c);
    let b = by_id("collapse");
    let _ = b.set_attribute("aria-label", if c { "Expand sidebar" } else { "Collapse sidebar" });
    set_title(&b, if c { "Expand sidebar" } else { "Collapse sidebar" });
}
/// Pages in nav order; Topics only while the topic list is on.
fn shown_views() -> Vec<&'static str> { let on = topics::enabled(&st()); VIEWS.iter().copied().filter(|v| on || *v != "topics").collect() }
/// Show or hide everything that belongs to the topic list: its tab, the garden card and the shortcut list.
fn apply_topics() {
    let on = topics::enabled(&st());
    for b in query_all_doc(".nav-item[data-view=\"topics\"]") { hide(&b, !on); }
    if let Some(g) = by_id("garden").parent_element() { hide(&g, !topics::gcse(&st())); }   // the garden shows the GCSE sciences
    let views = shown_views();
    set_text(&by_id("keys-max"), &views.len().to_string());
    let names: Vec<String> = views.iter().filter_map(|v| query(&format!(".nav-item[data-view=\"{v}\"] .lbl")).map(|e| text_of(&e))).collect();
    set_text(&by_id("keys-pages"), &names.join(", "));
    if !on && st().u("view") == "topics" { set_view("study"); }
}
pub fn set_view(v: &str) {
    let v = if shown_views().contains(&v) { v } else { "study" };
    sm(|s| s.ui.set("view", v));
    for n in VIEWS { hide(&by_id(&format!("view-{n}")), n != v); }
    for b in query_all_doc(".nav-item") {
        if attr(&b, "data-view") == v { let _ = b.set_attribute("aria-current", "page"); } else { let _ = b.remove_attribute("aria-current"); }
    }
    match v {
        "topics" => topics::render_topics(), "plan" => plan::render_plan(), "orbit" => habits::render_orbit(),
        "cards" => cards::render_cards(), "grades" => { grades::render_grades(); stats::render_stats(); } "settings" => settings::render_settings(), "study" => study::render_today(), _ => {}
    }
    study::update_clock();
    persist();
    win().scroll_to_with_x_and_y(0.0, 0.0);
}
pub fn render_all() {
    apply_topics();
    study::render_timer(); study::render_today(); tasks::render_tasks(); stats::render_stats(); topics::render_topics(); grades::render_grades(); side::render_side();
    if st().u("view") == "plan" { plan::render_plan(); }
}
fn redraw_look() { apply_theme(); persist(); settings::render_settings(); side::render_side(); }
fn set_palette(p: &str) { sm(|s| s.ui.set("palette", p)); redraw_look(); }
fn open_keys() { let d = dlg("keys-sheet"); if !d.open() { let _ = d.show_modal(); } }

fn bind() {
    for b in query_all_doc("[data-view]") { let v = attr(&b, "data-view"); on(&b, "click", move |_| set_view(&v)); }
    on_id("critter-pick", "change", |_| { let v = sel("critter-pick").value(); sm(|s| s.ui.set("animals", &v)); apply_critters(); persist(); });
    if let Ok(Some(mq)) = win().match_media(RAIL) { on(&mq, "change", |_| apply_sidebar()); }
    on_id("collapse", "click", |_| { sm(|s| { let c = if s.u("collapsed") == "1" { "0" } else { "1" }; s.ui.set("collapsed", c); }); apply_sidebar(); persist(); });
    on_id("due-go", "click", |_| { sm(|s| s.ui.set("topicFilter", "attention")); set_view("topics"); });
    for b in kids(&by_id("look-seg")) {
        let v = attr(&b, "data-lk");
        on(&b, "click", move |_| { sm(|s| s.ui.set("look", &v)); apply_theme(); apply_critters(); persist(); settings::render_settings(); side::render_side(); if !is_min() { side::draw_side(0.0, false); } });
    }
    for b in kids(&by_id("theme-seg")) {
        let v = attr(&b, "data-th");
        on(&b, "click", move |_| { sm(|s| s.ui.set("theme", &v)); redraw_look(); });
    }
    for (k, label, c) in PALETTES {
        let b = el("button").a("type", "button").c("swatch").a("data-pal", k).a("aria-pressed", "false").k(&el("i").s(&format!("background:{c}"))).x(label)
            .on("click", move |_| set_palette(k));
        let _ = by_id("pal-seg").append_child(&b);
    }
    on_id("keys-open", "click", |_| open_keys());
    on_id("nav-keys", "click", |_| open_keys());
    on_id("keys-close", "click", |_| dlg("keys-sheet").close());
    on(&doc(), "keydown", |e| {
        let k: web_sys::KeyboardEvent = e.unchecked_into();
        if k.ctrl_key() || k.meta_key() || k.alt_key() || k.default_prevented() { return; }
        let target: Option<web_sys::Element> = k.target().and_then(|t| t.dyn_into().ok());
        let tag = target.as_ref().map(|t| t.tag_name()).unwrap_or_default();
        let editable = target.as_ref().and_then(|t| t.dyn_ref::<web_sys::HtmlElement>().map(|h| h.is_content_editable())).unwrap_or(false);
        if tag == "INPUT" || tag == "TEXTAREA" || tag == "SELECT" || editable { return; }
        if query("dialog[open]").is_some() { return; }   // dialogs close themselves with Esc
        let key = k.key();
        if key == " " { if tag == "BUTTON" || tag == "A" { return; } k.prevent_default(); if study::running() { study::pause(); } else { study::start(); } return; }
        let views = shown_views();
        if key.len() == 1 { if let Some(n) = key.chars().next().and_then(|c| c.to_digit(10)) { if n >= 1 && (n as usize) <= views.len() { set_view(views[n as usize - 1]); return; } } }
        if key == "n" || key == "N" || key == "/" { k.prevent_default(); set_view("tasks"); focus(&by_id("task-text")); return; }
        if key == "p" || key == "P" {
            let cur = st().u("palette").to_string();
            let i = PALETTES.iter().position(|p| p.0 == cur).map(|i| i as i64).unwrap_or(-1);
            set_palette(PALETTES[((i + 1) as usize) % PALETTES.len()].0);
            return;
        }
        if key == "d" || key == "D" {
            let dark = match root_attr("data-theme") { Some(a) => a == "dark", None => media("(prefers-color-scheme: dark)") };
            sm(|s| s.ui.set("theme", if dark { "light" } else { "dark" }));
            redraw_look();
            return;
        }
        if key == "?" { open_keys(); }
    });
}

/* ---------- bridges ---------- */
/// Load data fetched from the account in place of this device's.
pub fn apply_data(v: serde_json::Value) {
    let new = { let s = st(); apply(&s, &v) };
    sm(|s| *s = new);
    persist(); study::fill_selects(); render_all(); settings::render_settings(); cards::after_apply();
    let cloud_done = v.get("settings").and_then(|s| s.get("setupDone")).and_then(|x| x.as_f64()) == Some(1.0);
    settings::after_apply(cloud_done);
}
/// Signed out or deleted: clear this device. It also stops every later save, or the unload and visibility handlers would write the data straight back.
pub fn wipe() { lm(|l| l.wiped = true); if let Some(s) = storage() { let _ = s.remove_item(KEY); } }
fn set_global(name: &str, f: &JsValue) { let _ = Reflect::set(&win(), &JsValue::from_str(name), f); }
fn bridges() {
    // For scripts outside the app (and the tests): what to save, how to load data, a confirm sheet, and wiping this device.
    set_global("studyLogData", &Closure::<dyn Fn() -> JsValue>::new(|| js_sys::JSON::parse(&settings::data_json(false)).unwrap_or(JsValue::NULL)).into_js_value());
    set_global("studyLogApply", &Closure::<dyn Fn(JsValue)>::new(|d: JsValue| {
        let txt = js_sys::JSON::stringify(&d).ok().and_then(|s| s.as_string()).unwrap_or_default();
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) { apply_data(v); }
    }).into_js_value());
    set_global("studyLogConfirm", &Closure::<dyn Fn(JsValue, JsValue, JsValue, JsValue, JsValue)>::new(|t: JsValue, b: JsValue, ok: JsValue, f: JsValue, hold: JsValue| {
        let s = |v: &JsValue| v.as_string().unwrap_or_default();
        confirm_sheet_hold(&s(&t), &s(&b), &s(&ok), hold.is_truthy(), move || { if let Some(f) = f.dyn_ref::<Function>() { let _ = f.call0(&JsValue::NULL); } });
    }).into_js_value());
    set_global("studyLogWipe", &Closure::<dyn Fn()>::new(wipe).into_js_value());
    // The Orbit desktop app calls this with Papers results.
    set_global("orbitPapers", &Closure::<dyn Fn(JsValue) -> u32>::new(|list: JsValue| {
        let txt = js_sys::JSON::stringify(&list).ok().and_then(|s| s.as_string()).unwrap_or_default();
        serde_json::from_str(&txt).map(|v| topics::orbit_papers(&v)).unwrap_or(0)
    }).into_js_value());
}

pub fn start() {
    let raw = storage().and_then(|s| s.get_item(KEY).ok().flatten());
    S.put(Some(load(raw)));
    L.put(Some(Local {
        intro_until: now_ms() + 900.0, wiped: false, toast_timer: 0.0, edit_mode: false, collapsed: Default::default(), focus_key: None, grade_edit: None,
        day: today_key(), tt_scrolled: false, build_opened: false, slot: None, new_habit_days: vec![0, 1, 2, 3, 4, 5, 6],
        reduce_motion: media("(prefers-reduced-motion: reduce)"), tiles_lit: String::new(),
    }));
    side::init();
    bridges();
    bind_sheets();
    study::bind(); tasks::bind(); topics::bind(); stats::bind(); grades::bind(); settings::bind(); plan::bind(); habits::bind(); side::bind(); cards::bind(); bind();
    on(&doc(), "visibilitychange", |_| study::tick());
    on(&win(), "beforeunload", |_| persist());

    apply_theme();
    apply_critters();
    study::build_ring();
    if !lm(|l| l.reduce_motion) { side::start_frames(); }
    apply_sidebar();
    study::fill_selects();
    render_all();
    settings::render_settings();
    let v = st().u("view").to_string();
    set_view(&v);
    study::update_clock();
    persist();
    interval(250, study::tick);
    // Once a minute: move the timetable's now line and refresh Up next. Skipped while a slot has focus, so keyboard users keep their place.
    let day = std::cell::RefCell::new(today_key());
    interval(60000, move || {
        let today = today_key();
        let was = day.replace(today.clone());
        if was != today {   // midnight passed with the page open: start the new day everywhere
            lm(|l| if l.day == was { l.day = today; });
            render_all();
            if st().u("view") == "orbit" { habits::render_orbit(); }
        }
        side::render_up_next();
        let grid = { let s = st(); s.u("view") == "plan" && s.u("planView") != "list" };
        let focused = doc().active_element().map(|a| by_id("tt").contains(Some(&a))).unwrap_or(false);
        if grid && !focused { plan::render_grid(); }
    });
    timeout(600, || if st().n("setupDone") == 0.0 { settings::open_setup(true); });
    timeout(900, || { let _ = by_id("ring").class_list().remove_1("intro"); });
    crate::motion::start();
    crate::status::start();
    crate::cloud::start();
}
