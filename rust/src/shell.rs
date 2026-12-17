// Theme, sidebar and views; keyboard shortcuts; the ASCII status line; start-up; and what cloud.js and games.js call.
use crate::prelude::*;
use js_sys::{Function, Object, Reflect};

const PALETTES: [(&str, &str, &str); 4] = [("night", "Night", "#6E9BFF"), ("sakura", "Sakura", "#FF8FB8"), ("mint", "Mint", "#2ED6A0"), ("ember", "Ember", "#FFA14A")];

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = orbitGames, js_name = init)] fn games_init(store: &JsValue);
    #[wasm_bindgen(js_namespace = orbitGames, js_name = show)] fn games_show();
    #[wasm_bindgen(js_namespace = orbitGames, js_name = hide)] fn games_hide();
}

/// Minimal look: no pixel art, no animal background. Exercise Book, Studio, ASCII, Aero and Chrome sit on top of it.
pub fn is_min() -> bool { matches!(st().u("look"), "minimal" | "book" | "studio" | "ascii" | "aero" | "chrome" | "swiss") }
pub fn apply_theme() {
    let (theme, pal, look) = { let s = st(); (s.u("theme").to_string(), s.u("palette").to_string(), s.u("look").to_string()) };
    set_root_attr("data-theme", if theme == "light" || theme == "dark" { Some(&theme) } else { None });
    let known = PALETTES.iter().any(|p| p.0 == pal);
    set_root_attr("data-palette", if known && pal != "night" { Some(&pal) } else { None });
    set_root_attr("data-look", if is_min() { Some("minimal") } else { None });
    set_root_attr("data-skin", if matches!(look.as_str(), "book" | "studio" | "ascii" | "aero" | "chrome" | "swiss") { Some(&look) } else { None });
}
/// Background animals run in a separate page (ascii-animals.html) shown behind the app.
pub fn apply_critters() {
    let k = st().u("animals").to_string();
    let f = by_id("critters");
    if is_min() { hide(&f, true); let _ = f.remove_attribute("src"); return; }
    hide(&f, k == "off");
    if k != "off" { let _ = f.set_attribute("src", &format!("ascii-animals.html?bg#{k}")); }
}
fn apply_sidebar() {
    let c = st().u("collapsed") == "1";
    toggle_class(&by_id("app"), "collapsed", c);
    let b = by_id("collapse");
    let _ = b.set_attribute("aria-label", if c { "Expand sidebar" } else { "Collapse sidebar" });
    set_title(&b, if c { "Expand sidebar" } else { "Collapse sidebar" });
}
pub fn set_view(v: &str) {
    let v = if VIEWS.contains(&v) { v } else { "study" };
    sm(|s| s.ui.set("view", v));
    for n in VIEWS { hide(&by_id(&format!("view-{n}")), n != v); }
    for b in query_all_doc(".nav-item") {
        if attr(&b, "data-view") == v { let _ = b.set_attribute("aria-current", "page"); } else { let _ = b.remove_attribute("aria-current"); }
    }
    match v {
        "stats" => stats::render_stats(), "topics" => topics::render_topics(), "plan" => plan::render_plan(), "orbit" => habits::render_orbit(),
        "grades" => grades::render_grades(), "settings" => settings::render_settings(), "study" => study::render_today(), _ => {}
    }
    if v == "games" { games_show(); } else { games_hide(); }
    study::update_clock();
    persist();
    win().scroll_to_with_x_and_y(0.0, 0.0);
}
pub fn render_all() {
    study::render_timer(); study::render_today(); tasks::render_tasks(); stats::render_stats(); topics::render_topics(); grades::render_grades(); side::render_side();
    if st().u("view") == "plan" { plan::render_plan(); }
}
fn redraw_look() { apply_theme(); persist(); settings::render_settings(); side::render_side(); }
fn set_palette(p: &str) { sm(|s| s.ui.set("palette", p)); redraw_look(); }
fn open_keys() { let d = dlg("keys-sheet"); if !d.open() { let _ = d.show_modal(); } }

fn bind() {
    for b in query_all_doc("[data-view]") { let v = attr(&b, "data-view"); on(&b, "click", move |_| set_view(&v)); }
    on_id("critter-pick", "change", |_| { let v = sel("critter-pick").value(); sm(|s| s.ui.set("animals", &v)); apply_critters(); persist(); });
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
        let views = ["study", "tasks", "topics", "plan", "orbit", "grades", "stats", "settings"];
        if key.len() == 1 { if let Some(n) = key.chars().next().and_then(|c| c.to_digit(10)) { if (1..=8).contains(&n) { set_view(views[n as usize - 1]); return; } } }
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

/* ASCII look: a terminal status line along the bottom (spinner, what the timer is doing, a session bar, today, a clock)
   and page titles that type themselves out. Runs 10 times a second; does nothing in the other looks. */
struct Ascii { n: u64, view: String, typing: Option<(web_sys::Element, Vec<char>, usize)> }
static ASCII: G<Ascii> = G::new();
fn ascii_line() {
    let (look, view) = { let s = st(); (s.u("look").to_string(), s.u("view").to_string()) };
    let mut a = ASCII.get_mut();
    if look != "ascii" {
        if let Some((e, full, _)) = a.typing.take() { set_text(&e, &full.iter().collect::<String>()); }
        a.view.clear();
        return;
    }
    a.n += 1;
    let n = a.n;
    let (el_, run, w) = (study::elapsed(), study::running(), 28usize);
    if view != a.view {   // a new page: type its title out, one letter per tick
        a.view = view.clone();
        if let Some((e, full, _)) = a.typing.take() { set_text(&e, &full.iter().collect::<String>()); }
        let h = opt_id(&format!("view-{view}")).and_then(|v| v.query_selector("h1").ok().flatten());
        a.typing = h.filter(|h| h.children().length() == 0 && !lm(|l| l.reduce_motion)).map(|h| { let full: Vec<char> = text_of(&h).chars().collect(); (h, full, 0) });
    }
    let mut done = false;
    if let Some((e, full, k)) = a.typing.as_mut() { *k += 1; set_text(e, &full.iter().take(*k).collect::<String>()); done = *k >= full.len(); }
    if done { a.typing = None; }
    drop(a);
    let target = st().timer.target_sec;
    let frac = if study::is_countdown() { (el_ / (target * 1000.0)).min(1.0) } else { (el_ % 3600000.0) / 3600000.0 };
    let fill = jround(frac * w as f64) as usize;
    let mut bar = String::new();
    if run {   // filled part with a bright '=' running along it, '>' at the head
        let shine = (n % (fill as u64 + 6)) as usize;
        for i in 0..w { bar.push(if i < fill { if i == shine { '=' } else { '#' } } else if i == fill { '>' } else { '.' }); }
    } else if el_ > 0.0 {   // paused: the head blinks
        for i in 0..w { bar.push(if i < fill { '#' } else if i == fill && n % 10 < 5 { '>' } else { '.' }); }
    } else {   // nothing running: a dot drifts back and forth
        let p = (n % ((w as u64 - 1) * 2)) as usize;
        let at = if p < w { p } else { (w - 1) * 2 - p };
        for i in 0..w { bar.push(if i == at { 'o' } else { '.' }); }
    }
    let sub = sel("t-subject");
    let name = if sub.selected_index() >= 0 { sub.options().item(sub.selected_index() as u32).map(|o| text_of(&o).to_lowercase()).unwrap_or_default() } else { String::new() };
    let clock = text_of(&by_id("clock"));
    let left = if run { format!("{} {}{} · {}", ['|', '/', '-', '\\'][(n % 4) as usize], if study::is_focus() { "focusing" } else { "on a break" }, if name.is_empty() { String::new() } else { format!(" · {name}") }, clock) }
        else if el_ > 0.0 { format!("= paused · {clock}") } else { format!("$ ready{}", if n % 10 < 5 { "_" } else { " " }) };
    let nw = now();
    let hm = format!("{}{}{}", pad(nw.get_hours() as f64), if n % 10 < 5 { ":" } else { " " }, pad(nw.get_minutes() as f64));
    let right = format!("today {} · streak {} · {}", text_of(&by_id("today-big")), text_of(&by_id("streak-big")), hm);
    let l = by_id("ab-left");
    if text_of(&l) != left { set_text(&l, &left); }
    set_text(&by_id("ab-bar"), &format!("[{}] {:>3}%", bar, ns(jround(frac * 100.0))));
    let rt = by_id("ab-right");
    if text_of(&rt) != right { set_text(&rt, &right); }
}

/* ---------- bridges ---------- */
fn set_global(name: &str, f: &JsValue) { let _ = Reflect::set(&win(), &JsValue::from_str(name), f); }
fn bridges() {
    // cloud sync (cloud.js) uses these: what to save, how to load what it fetched, a confirm sheet, and wiping this device.
    // The wipe stops every later save too, or the unload and visibility handlers would write the data straight back.
    set_global("studyLogData", &Closure::<dyn Fn() -> JsValue>::new(|| js_sys::JSON::parse(&settings::data_json(false)).unwrap_or(JsValue::NULL)).into_js_value());
    set_global("studyLogApply", &Closure::<dyn Fn(JsValue)>::new(|d: JsValue| {
        let txt = js_sys::JSON::stringify(&d).ok().and_then(|s| s.as_string()).unwrap_or_default();
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) else { return };
        let new = { let s = st(); apply(&s, &v) };
        sm(|s| *s = new);
        persist(); study::fill_selects(); render_all(); settings::render_settings();
        let cloud_done = v.get("settings").and_then(|s| s.get("setupDone")).and_then(|x| x.as_f64()) == Some(1.0);
        settings::after_apply(cloud_done);
    }).into_js_value());
    set_global("studyLogConfirm", &Closure::<dyn Fn(JsValue, JsValue, JsValue, JsValue, JsValue)>::new(|t: JsValue, b: JsValue, ok: JsValue, f: JsValue, hold: JsValue| {
        let s = |v: &JsValue| v.as_string().unwrap_or_default();
        confirm_sheet_hold(&s(&t), &s(&b), &s(&ok), hold.is_truthy(), move || { if let Some(f) = f.dyn_ref::<Function>() { let _ = f.call0(&JsValue::NULL); } });
    }).into_js_value());
    set_global("studyLogWipe", &Closure::<dyn Fn()>::new(|| { lm(|l| l.wiped = true); if let Some(s) = storage() { let _ = s.remove_item(KEY); } }).into_js_value());
    // The Orbit desktop app calls this with Papers results.
    set_global("orbitPapers", &Closure::<dyn Fn(JsValue) -> u32>::new(|list: JsValue| {
        let txt = js_sys::JSON::stringify(&list).ok().and_then(|s| s.as_string()).unwrap_or_default();
        serde_json::from_str(&txt).map(|v| topics::orbit_papers(&v)).unwrap_or(0)
    }).into_js_value());
    // games.js keeps its best scores in settings and remembers the last game in ui.
    let store = Object::new();
    let _ = Reflect::set(&store, &"best".into(), &Closure::<dyn Fn(JsValue) -> f64>::new(|g: JsValue| st().settings.0.get(&format!("g{}", g.as_string().unwrap_or_default())).copied().unwrap_or(0.0)).into_js_value());
    let _ = Reflect::set(&store, &"save".into(), &Closure::<dyn Fn(JsValue, f64)>::new(|g: JsValue, v: f64| { let k = format!("g{}", g.as_string().unwrap_or_default()); sm(|s| s.settings.set(&k, v)); persist(); }).into_js_value());
    let _ = Reflect::set(&store, &"game".into(), &Closure::<dyn Fn() -> String>::new(|| st().u("game").to_string()).into_js_value());
    let _ = Reflect::set(&store, &"setGame".into(), &Closure::<dyn Fn(JsValue)>::new(|g: JsValue| { let g = g.as_string().unwrap_or_default(); if st().u("game") != g { sm(|s| s.ui.set("game", &g)); persist(); } }).into_js_value());
    games_init(&store);
}

pub fn start() {
    let raw = storage().and_then(|s| s.get_item(KEY).ok().flatten());
    S.put(Some(load(raw)));
    L.put(Some(Local {
        intro_until: now_ms() + 900.0, wiped: false, toast_timer: 0.0, edit_mode: false, collapsed: Default::default(), focus_key: None, grade_edit: None,
        day: today_key(), tt_scrolled: false, build_opened: false, slot: None, new_habit_days: vec![0, 1, 2, 3, 4, 5, 6],
        reduce_motion: media("(prefers-reduced-motion: reduce)"), tiles_lit: String::new(),
    }));
    ASCII.put(Some(Ascii { n: 0, view: String::new(), typing: None }));
    side::init();
    bridges();
    bind_sheets();
    study::bind(); tasks::bind(); topics::bind(); stats::bind(); settings::bind(); plan::bind(); habits::bind(); side::bind(); bind();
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
    interval(60000, || {
        side::render_up_next();
        let grid = { let s = st(); s.u("view") == "plan" && s.u("planView") != "list" };
        let focused = doc().active_element().map(|a| by_id("tt").contains(Some(&a))).unwrap_or(false);
        if grid && !focused { plan::render_grid(); }
    });
    interval(100, ascii_line);
    timeout(600, || if st().n("setupDone") == 0.0 { settings::open_setup(true); });
    timeout(900, || { let _ = by_id("ring").class_list().remove_1("intro"); });
}
