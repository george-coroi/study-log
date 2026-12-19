// Small movements that make changes easy to follow; the app works the same without them.
//  - The pressed option in a single-choice group glides to the new one: the leading edge moves first, the back follows.
//  - Sheets grow out of the button that opened them.
//  - Buttons marked data-hold confirm only after being held down; letting go early drains the fill back.
//  - In the Swiss look, light follows the pointer across glass panels and the main button leans toward the pointer;
//    in Chromium each glass panel also gets a map that bends the gradient along its edges.
// Each movement is under 300 ms and can be interrupted. With reduced motion on, nothing moves: the glide and the
// grow are skipped, and the hold fill still shows how long is left. (motion.js is the same for the JavaScript build.)
use crate::dom::*;
use crate::js;
use js_sys::{Promise, WeakMap, WeakSet};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{
    AddEventListenerOptions, DomRect, Element, Event, HtmlElement, KeyboardEvent, MouseEvent, MutationObserver, MutationObserverInit,
    PointerEvent, ResizeObserver, ResizeObserverBoxOptions, ResizeObserverEntry, ResizeObserverOptions, ResizeObserverSize,
};

fn calm() -> bool { media("(prefers-reduced-motion: reduce)") }
fn target_el(e: &Event) -> Option<Element> { e.target().and_then(|t| t.dyn_into::<Element>().ok()) }
fn closest(e: &Element, q: &str) -> Option<Element> { e.closest(q).ok().flatten() }
fn rect(e: &Element) -> DomRect { e.get_bounding_client_rect() }
fn now() -> f64 { win().performance().map(|p| p.now()).unwrap_or(0.0) }
fn listen(ev: &str, capture: bool, passive: bool, f: impl FnMut(Event) + 'static) {
    let o = AddEventListenerOptions::new();
    o.set_capture(capture);
    o.set_passive(passive);
    let cb = Closure::<dyn FnMut(Event)>::new(f).into_js_value();
    let _ = doc().add_event_listener_with_callback_and_add_event_listener_options(ev, cb.unchecked_ref(), &o);
}
fn observe(target: &web_sys::Node, init: &MutationObserverInit, f: impl FnMut(js_sys::Array) + 'static) {
    let cb = Closure::<dyn FnMut(js_sys::Array)>::new(f).into_js_value();
    if let Ok(m) = MutationObserver::new(cb.unchecked_ref()) { let _ = m.observe_with_options(target, init); }
}

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static GHOSTS: WeakMap = WeakMap::new();   // seg -> its gliding ghost
}
/// True once motion is running: only then can a button wait to be held (see state::confirm_sheet_hold).
pub fn running() -> bool { ON.with(|o| o.get()) }

pub fn start() {
    ON.with(|o| o.set(true));
    js::set(&win(), "orbitMotion", &true.into());   // lets a test, or anything outside, see that motion is on
    glides();
    grow_sheets();
    hold();
    swiss_light();
    lens();
}

/* ---------- tap pill glide ---------- */
fn pressed_in(seg: &Element) -> Vec<Element> { query_all(seg, ":scope > button[aria-pressed=\"true\"]") }
fn glides() {
    listen("click", true, false, |e| {
        if calm() { return; }
        let Some(btn) = target_el(&e).and_then(|t| closest(&t, ".seg > button")) else { return };
        let Some(seg) = btn.parent_element() else { return };
        let before = pressed_in(&seg);
        if before.len() != 1 || before[0] == btn { return; }   // a multi-select group, or nothing changes
        let running = GHOSTS.with(|g| g.get(&seg)).dyn_into::<Element>().ok();
        let from = rect(running.as_ref().unwrap_or(&before[0]));   // start from wherever a glide in progress has got to
        let first = before[0].clone();
        let f = Closure::once(move |_: f64| {            // the app has re-rendered by now, and nothing is painted yet
            let after = pressed_in(&seg);
            if seg.is_connected() && after.len() == 1 && after[0] != first { glide(&seg, &from, &after[0]); }
        });
        raf(f.into_js_value().unchecked_ref());
    });
}
fn glide(seg: &Element, from: &DomRect, to: &Element) {
    let old = GHOSTS.with(|g| g.get(seg));
    if let Ok(old) = old.dyn_into::<Element>() {
        if let Ok(t) = js::get(&old, "__to").dyn_into::<Element>() { toggle_class(&t, "glide-to", false); }
        old.remove();
        GHOSTS.with(|g| g.delete(seg));
    }
    let Some(cs) = win().get_computed_style(to).ok().flatten() else { return };
    let p = |k: &str| cs.get_property_value(k).unwrap_or_default();
    let (bg, img, shadow) = (p("background-color"), p("background-image"), p("box-shadow"));
    if img == "none" && bg == "rgba(0, 0, 0, 0)" && shadow == "none" { return; }   // looks with no thumb (ASCII) have nothing to move
    let (s, t, z) = (rect(seg), rect(to), zoom());
    let (ox, oy, w) = (s.left() + seg.client_left() as f64 * z, s.top() + seg.client_top() as f64 * z, seg.client_width() as f64 * z);
    let g = el("span").c("seg-ghost").a("aria-hidden", "true").s(&format!(
        "top:{}px;height:{}px;left:{}px;right:{}px;background-color:{bg};background-image:{img};box-shadow:{shadow};border-radius:{};",
        (t.top() - oy) / z, t.height() / z, (t.left() - ox) / z, (w - (t.right() - ox)) / z, p("border-radius")));
    js::set(&g, "__to", to);
    let _ = seg.append_child(&g);
    GHOSTS.with(|m| m.set(seg, &g));
    toggle_class(to, "glide-to", true);
    let right = t.left() > from.left();
    let ease = js::s("cubic-bezier(0.32, 0.72, 0, 1)");
    let lead = js::obj(&[("duration", 200.into()), ("easing", ease.clone())]);
    let tail = js::obj(&[("duration", 230.into()), ("delay", 50.into()), ("easing", ease), ("fill", js::s("backwards"))]);
    let frames = |k: &str, a: f64, b: f64| js::obj(&[(k, js_sys::Array::of2(&js::s(&format!("{a}px")), &js::s(&format!("{b}px"))).into())]);
    let a = js::call(&g, "animate", &[frames("left", (from.left() - ox) / z, (t.left() - ox) / z), if right { tail.clone() } else { lead.clone() }]);
    let b = js::call(&g, "animate", &[frames("right", (w - (from.right() - ox)) / z, (w - (t.right() - ox)) / z), if right { lead } else { tail }]);
    let both = Promise::all(&js_sys::Array::of2(&js::get(&a, "finished"), &js::get(&b, "finished")));
    let (seg, to, g2) = (seg.clone(), to.clone(), g.clone());
    let done = move || {
        if GHOSTS.with(|m| m.get(&seg)) != JsValue::from(&g2) { return; }   // a newer glide took over and cleaned up
        g2.remove(); GHOSTS.with(|m| m.delete(&seg)); toggle_class(&to, "glide-to", false);
    };
    let done2 = done.clone();
    let _ = js::then(&both, move |_| done(), move |_| done2());
}

/* ---------- sheets grow from what opened them ---------- */
fn grow_sheets() {
    thread_local! { static LAST: Cell<(f64, f64, f64)> = const { Cell::new((0.0, 0.0, -1e9)) }; }
    listen("pointerdown", true, false, |e| {
        let m: &MouseEvent = e.unchecked_ref();
        LAST.with(|l| l.set((m.client_x() as f64, m.client_y() as f64, now())));
    });
    listen("keydown", true, false, |_| LAST.with(|l| { let (x, y, _) = l.get(); l.set((x, y, -1e9)); }));   // from the keyboard: grow from the centre
    let init = MutationObserverInit::new();
    init.set_subtree(true); init.set_attributes(true); init.set_attribute_filter(&js_sys::Array::of1(&js::s("open")));
    observe(&doc().body().unwrap(), &init, |list| {
        for m in list.iter() {
            let Ok(d) = js::get(&m, "target").dyn_into::<Element>() else { continue };
            if !d.has_attribute("open") || !d.class_list().contains("sheet") { continue; }
            set_style(&d, "transform-origin", "");
            let (x, y, t) = LAST.with(|l| l.get());
            if now() - t > 1000.0 || win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0) <= 720.0 { continue; }   // keyboard, or a phone's bottom sheet
            let r = rect(&d);
            set_style(&d, "transform-origin", &format!("{}px {}px", ((x - r.left()) / zoom()).round(), ((y - r.top()) / zoom()).round()));
        }
    });
}

/* ---------- hold to confirm ---------- */
const HOLD_MS: i32 = 900;
fn hold_btn(e: &Event) -> Option<Element> { target_el(e).and_then(|t| closest(&t, "[data-hold]")) }
fn hold_start(b: &Element) {
    if disabled(b) || js::get(b, "__hold").is_truthy() { return; }
    toggle_class(b, "holding", true);
    let b2 = b.clone();
    let id = timeout(HOLD_MS, move || { hold_stop(&b2); if let Ok(ev) = Event::new("hold") { let _ = b2.dispatch_event(&ev); } });
    js::set(b, "__hold", &id.into());
}
fn hold_stop(b: &Element) {
    let id = js::get(b, "__hold").as_f64().unwrap_or(0.0);
    if id != 0.0 { clear_timeout(id); }
    js::set(b, "__hold", &0.into());
    toggle_class(b, "holding", false);
}
fn hold() {
    listen("pointerdown", false, false, |e| {
        let p: &PointerEvent = e.unchecked_ref();
        if let Some(b) = hold_btn(&e) { if p.button() == 0 { hold_start(&b); } }
    });
    for ev in ["pointerup", "pointerleave", "pointercancel"] {
        listen(ev, true, false, |e| if let Some(b) = hold_btn(&e) { hold_stop(&b); });
    }
    listen("keydown", false, false, |e| {
        let k: &KeyboardEvent = e.unchecked_ref();
        let Some(b) = hold_btn(&e) else { return };
        if k.key() != " " && k.key() != "Enter" { return; }
        e.prevent_default();
        if !k.repeat() { hold_start(&b); }
    });
    listen("keyup", false, false, |e| {
        let k: &KeyboardEvent = e.unchecked_ref();
        if let Some(b) = hold_btn(&e) { if k.key() == " " || k.key() == "Enter" { hold_stop(&b); } }
    });
    listen("contextmenu", false, false, |e| if hold_btn(&e).is_some() { e.prevent_default(); });   // a long press on a phone
    listen("close", true, false, |e| if let Some(t) = target_el(&e) { for b in query_all(&t, "[data-hold]") { hold_stop(&b); } });
}

/* ---------- Swiss look: liquid light and magnetic main buttons ---------- */
// Only with a mouse or trackpad, and only when motion is allowed. --px/--py say where the pointer is over a panel
// (the light on its glass drifts there); --mag-x/--mag-y nudge the main button (at most 6px).
fn swiss() -> bool { root_attr("data-skin").as_deref() == Some("swiss") }
struct Pt { x: f64, y: f64, el: Option<Element>, frame: bool, lit: Option<Element>, mag: Option<Element> }
thread_local! { static PT: RefCell<Pt> = const { RefCell::new(Pt { x: 0.0, y: 0.0, el: None, frame: false, lit: None, mag: None }) }; }
fn unset(e: &Option<Element>, a: &str, b: &str) {
    if let Some(e) = e { let st = e.unchecked_ref::<HtmlElement>().style(); let _ = st.remove_property(a); let _ = st.remove_property(b); }
}
fn paint() {
    PT.with(|p| {
        let mut p = p.borrow_mut();
        p.frame = false;
        let on = p.el.is_some() && swiss() && media("(hover: hover) and (pointer: fine)") && !calm();
        let t = if on { p.el.clone() } else { None };
        let b = t.as_ref().and_then(|t| closest(t, ".block, .sidebar"));
        if p.lit != b { unset(&p.lit, "--px", "--py"); p.lit = b.clone(); }
        if let Some(b) = &b {
            let r = rect(b);
            set_style(b, "--px", &format!("{}px", ((p.x - r.left()) / zoom()).round()));
            set_style(b, "--py", &format!("{}px", ((p.y - r.top()) / zoom()).round()));
        }
        let m = t.as_ref().and_then(|t| closest(t, ".btn.primary:not(:disabled)"));
        if p.mag != m { unset(&p.mag, "--mag-x", "--mag-y"); p.mag = m.clone(); }
        if let Some(m) = &m {
            let q = rect(m);
            let lean = |d: f64| format!("{:.1}px", (d * 0.2).clamp(-6.0, 6.0));
            set_style(m, "--mag-x", &lean((p.x - q.left() - q.width() / 2.0) / zoom()));
            set_style(m, "--mag-y", &lean((p.y - q.top() - q.height() / 2.0) / zoom()));
        }
    });
}
fn ask_paint() { if !PT.with(|p| std::mem::replace(&mut p.borrow_mut().frame, true)) { raf(&func(|_| paint())); } }
fn swiss_light() {
    // Glass that bends what is behind it only renders in Chromium, and CSS cannot test for that, so data-lens turns it on there.
    if win().navigator().user_agent().map(|u| u.contains("Chrome/")).unwrap_or(false) { set_root_attr("data-lens", Some("")); }
    listen("pointermove", false, true, |e| {
        let m: &MouseEvent = e.unchecked_ref();
        let go = PT.with(|p| {
            let mut p = p.borrow_mut();
            p.x = m.client_x() as f64; p.y = m.client_y() as f64; p.el = target_el(&e);
            p.lit.is_some() || p.mag.is_some()
        });
        if go || swiss() { ask_paint(); }
    });
    on(&doc().document_element().unwrap(), "pointerleave", |_| { PT.with(|p| p.borrow_mut().el = None); ask_paint(); });
}

/* ---------- Swiss look: glass panels that bend the gradient along their edges (Chromium) ---------- */
// Like Apple's Liquid Glass: the middle of a pane is flat and clear, and its rim bends what is behind it. The bend is a
// displacement map drawn at the panel's own size, so the band of bent colour is the same width on every panel whatever
// its shape. Red rises from left to right and green from top to bottom; a blurred mid-grey rect covers the middle, where
// nothing moves. Near an edge the map pulls colour from further inside the pane. --lg on a panel names its filter; panels
// of the same size share one, and a filter no panel uses is removed.
const NS: &str = "http://www.w3.org/2000/svg";
thread_local! {
    static LENS_USE: RefCell<HashMap<String, u32>> = RefCell::new(HashMap::new());
    static LENS_OF: WeakMap = WeakMap::new();
    static LENS_SEEN: WeakSet = WeakSet::new();
    static LENS_RO: RefCell<Option<ResizeObserver>> = const { RefCell::new(None) };
}
fn lens_map(w: f64, h: f64, r: f64, b: f64) -> String {
    format!(concat!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}'><defs>",
        "<linearGradient id='r' x2='1'><stop stop-color='#000'/><stop offset='1' stop-color='#f00'/></linearGradient>",
        "<linearGradient id='g' x2='0' y2='1'><stop stop-color='#000'/><stop offset='1' stop-color='#0f0'/></linearGradient>",
        "<filter id='b' x='-20%' y='-20%' width='140%' height='140%'><feGaussianBlur stdDeviation='{sd}'/></filter></defs>",
        "<rect width='{w}' height='{h}' fill='url(#r)'/><rect width='{w}' height='{h}' fill='url(#g)' style='mix-blend-mode:screen'/>",
        "<rect x='{b}' y='{b}' width='{iw}' height='{ih}' rx='{rx}' fill='#808000' filter='url(#b)'/></svg>"),
        w = w, h = h, sd = b / 2.0, b = b, iw = w - 2.0 * b, ih = h - 2.0 * b, rx = (r - b / 2.0).max(0.0))
}
fn lens_make(id: &str, w: f64, h: f64, r: f64) {
    let Some(home) = opt_id("lens") else { return };
    let b = (w.min(h) / 6.0).clamp(8.0, 20.0).round();
    let mk = |t: &str| doc().create_element_ns(Some(NS), t).unwrap();
    let (f, img, d) = (mk("filter"), mk("feImage"), mk("feDisplacementMap"));
    f.set_id(id);
    let set = |e: &Element, list: &[(&str, &str)]| for (k, v) in list { let _ = e.set_attribute(k, v); };
    set(&f, &[("x", "0"), ("y", "0"), ("width", "100%"), ("height", "100%"), ("color-interpolation-filters", "sRGB")]);
    let href = format!("data:image/svg+xml,{}", String::from(js_sys::encode_uri_component(&lens_map(w, h, r, b))));
    set(&img, &[("x", "0"), ("y", "0"), ("width", "100%"), ("height", "100%"), ("preserveAspectRatio", "none"), ("result", "map"), ("href", &href)]);
    set(&d, &[("in", "SourceGraphic"), ("in2", "map"), ("scale", &(-3.0 * b).to_string()), ("xChannelSelector", "R"), ("yChannelSelector", "G")]);
    let _ = f.append_child(&img); let _ = f.append_child(&d);
    if let Some(p) = home.parent_node() { let _ = p.append_child(&f); }
}
fn lens_fit(e: &Element, w: f64, h: f64) {
    let old = LENS_OF.with(|m| m.get(e)).as_string().unwrap_or_default();
    let mut id = String::new();
    if w > 0.0 && h > 0.0 && swiss() {
        let (w, h) = (w.round(), h.round());
        let r = win().get_computed_style(e).ok().flatten()
            .and_then(|c| c.get_property_value("border-top-left-radius").ok())
            .and_then(|v| v.trim_end_matches("px").parse::<f64>().ok()).unwrap_or(0.0).round();
        id = format!("lg-{w}-{h}-{r}");
        if id != old && !LENS_USE.with(|u| u.borrow().contains_key(&id)) { lens_make(&id, w, h, r); }
    }
    if id == old { return; }
    if !id.is_empty() {
        LENS_USE.with(|u| *u.borrow_mut().entry(id.clone()).or_insert(0) += 1);
        set_style(e, "--lg", &format!("url(#{id})"));
        LENS_OF.with(|m| m.set(e, &js::s(&id)));
    } else {
        let _ = e.unchecked_ref::<HtmlElement>().style().remove_property("--lg");
        LENS_OF.with(|m| m.delete(e));
    }
    if !old.is_empty() {
        let gone = LENS_USE.with(|u| {
            let mut u = u.borrow_mut();
            let n = u.get_mut(&old).map(|n| { *n = n.saturating_sub(1); *n }).unwrap_or(0);
            if n == 0 { u.remove(&old); }
            n == 0
        });
        if gone { if let Some(f) = opt_id(&old) { f.remove(); } }
    }
}
fn lens_scan(again: bool) {
    LENS_RO.with(|ro| {
        let ro = ro.borrow();
        let Some(ro) = ro.as_ref() else { return };
        let o = ResizeObserverOptions::new();
        o.set_box(ResizeObserverBoxOptions::BorderBox);
        for e in query_all_doc(".block, .sidebar") {
            if LENS_SEEN.with(|s| s.has(&e)) && !again { continue; }
            LENS_SEEN.with(|s| s.add(&e));
            ro.unobserve(&e);
            ro.observe_with_options(&e, &o);   // observing reports the size at once
        }
    });
}
fn lens() {
    if root_attr("data-lens").is_none() || opt_id("lens").is_none() { return; }
    let cb = Closure::<dyn FnMut(js_sys::Array)>::new(|list: js_sys::Array| {
        for entry in list.iter() {
            let entry: ResizeObserverEntry = entry.unchecked_into();
            let size = entry.border_box_size().get(0).dyn_into::<ResizeObserverSize>().ok();
            let (w, h) = match size { Some(s) => (s.inline_size(), s.block_size()), None => { let r = entry.content_rect(); (r.width(), r.height()) } };
            lens_fit(&entry.target(), w, h);
        }
    }).into_js_value();
    let Ok(ro) = ResizeObserver::new(cb.unchecked_ref()) else { return };
    LENS_RO.with(|r| *r.borrow_mut() = Some(ro));
    thread_local! { static SOON: Cell<f64> = const { Cell::new(0.0) }; }
    let tree = MutationObserverInit::new();
    tree.set_child_list(true); tree.set_subtree(true);
    observe(&doc().body().unwrap(), &tree, |_| {
        if SOON.with(|s| s.get()) == 0.0 { SOON.with(|s| s.set(timeout(150, || { SOON.with(|s| s.set(0.0)); lens_scan(false); }))); }
    });
    let look = MutationObserverInit::new();
    look.set_attributes(true); look.set_attribute_filter(&js_sys::Array::of2(&js::s("data-skin"), &js::s("data-look")));
    observe(&doc().document_element().unwrap(), &look, |_| lens_scan(true));
    lens_scan(false);
}
