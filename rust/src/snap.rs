// Exercise Book: round what CSS can't to whole 24px squares, so boxes, rows and buttons start and end on the page's
// square lines. (grid-snap.js is the same for the JavaScript build.)
use crate::dom::*;
use crate::js;
use std::cell::Cell;
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Element, HtmlElement, MutationObserver, MutationObserverInit};

const U: f64 = 24.0;
thread_local! {
    static QUEUED: Cell<bool> = const { Cell::new(false) };
    static SAVED: js_sys::Map = js_sys::Map::new();   // element -> its own inline style before snapping, so it can be put back
}
fn up(v: f64) -> f64 { (v / U - 0.01).ceil() * U }   // -0.01: ignore sub-pixel rounding
fn css(e: &Element) -> web_sys::CssStyleDeclaration { e.unchecked_ref::<HtmlElement>().style() }
fn mark(e: &Element) { SAVED.with(|m| if !m.has(e) { m.set(e, &js::s(&css(e).css_text())); }); }
fn px(e: &Element, k: &str) -> f64 {
    win().get_computed_style(e).ok().flatten().and_then(|c| c.get_property_value(k).ok())
        .and_then(|v| v.trim_end_matches("px").parse().ok()).unwrap_or(0.0)
}
fn computed(e: &Element, k: &str) -> String { win().get_computed_style(e).ok().flatten().and_then(|c| c.get_property_value(k).ok()).unwrap_or_default() }
fn set(e: &Element, k: &str, v: &str) { let _ = css(e).set_property(k, v); }

/// How far el's left or top edge is from the next square line of its pane (.main or .side).
fn off(e: &Element, top: bool) -> f64 {
    let Some(pane) = e.closest(".main, .side").ok().flatten() else { return 0.0 };
    let (p, r) = (pane.get_bounding_client_rect(), e.get_bounding_client_rect());
    let v = if top { r.top() - p.top() - px(&pane, "border-top-width") + pane.scroll_top() as f64 }
            else { r.left() - p.left() - px(&pane, "border-left-width") + pane.scroll_left() as f64 };
    up(v) - v
}
/// Layout items: push down with margin, re-measured until the edge sits on a line.
fn nudge_down(e: &Element) {
    mark(e); set(e, "margin-top", "");
    // a margin can merge into the one above it; move that gap onto this item so the push always counts
    if let Some(prev) = e.previous_element_sibling() {
        mark(&prev); set(&prev, "margin-bottom", "");
        let pmb = px(&prev, "margin-bottom");
        let d = e.parent_element().map(|p| computed(&p, "display")).unwrap_or_default();
        if pmb > 0.0 && !d.contains("grid") && !d.contains("flex") {
            set(&prev, "margin-bottom", "0px");
            set(e, "margin-top", &format!("{}px", pmb.max(px(e, "margin-top"))));
        }
    }
    let mut d = off(e, true);
    let mut i = 0;
    while d > 0.5 && i < 4 { set(e, "margin-top", &format!("{}px", px(e, "margin-top") + d)); d = off(e, true); i += 1; }
}
fn shift_button(b: &Element) {
    mark(b); set(b, "translate", "");
    let near = |d: f64| if d > U / 2.0 { d - U } else { d };   // nearest line, up or down
    let (dx, dy) = (near(off(b, false)), near(off(b, true)));
    if dx.abs() > 0.5 || dy.abs() > 0.5 { set(b, "translate", &format!("{dx}px {dy}px")); }
}
fn vis(q: &str) -> Vec<Element> { query_all_doc(q).into_iter().filter(|e| e.get_bounding_client_rect().width() > 0.0).collect() }
fn run() {
    QUEUED.with(|q| q.set(false));
    // only the Exercise Book look, and not on phones: otherwise undo any snapping and stop
    if root_attr("data-skin").as_deref() != Some("book") || media("(max-width: 720px)") {
        SAVED.with(|m| {
            m.for_each(&mut |css_text, e| { if let Ok(e) = e.dyn_into::<Element>() { css(&e).set_css_text(&css_text.as_string().unwrap_or_default()); } });
            m.clear();
        });
        return;
    }
    // 1. buttons: whole squares wide (at least 4 for a normal button, 2 for a tab)
    for b in vis(":is(.main, .side) :is(.btn, .seg button, .tab)") {
        if b.closest(".side .seg, #habit-days").ok().flatten().is_some() { continue; }   // fixed sizes in CSS
        mark(&b); set(&b, "width", "");
        let min = if b.closest(".seg, .tabs").ok().flatten().is_some() { 2.0 * U } else { 4.0 * U };
        set(&b, "width", &format!("{}px", up(b.get_bounding_client_rect().width()).max(min)));
    }
    let boxes = || for e in vis(":is(.main, .side) :is(.block, .trow)") {   // boxes: whole squares tall
        mark(&e); set(&e, "min-height", "");
        set(&e, "min-height", &format!("{}px", up(e.get_bounding_client_rect().height())));
    };
    let stacked = || for e in vis(".main :is(:is(.stack, .grid12, .split, .page-head + *, .block, .block > form, details.add > form) > *, .block, .row-between, .sum, :is(div, section):has(> h2 + .block))") {
        nudge_down(&e);   // everything stacked down the page starts on a line (document order: outer before inner)
    };
    // heights and positions depend on each other, so settle them twice
    boxes(); stacked(); boxes(); stacked();
    // 2. buttons last, once everything around them has settled
    for b in vis(":is(.main, .side) :is(.btn, .tab)") { shift_button(&b); }
}
fn later() { if !QUEUED.with(|q| q.replace(true)) { raf(&func(|_| run())); } }

pub fn start() {
    on(&win(), "resize", |_| later());
    on(&win(), "load", |_| later());
    if let Ok(fonts) = js::get(&doc(), "fonts").dyn_into::<js_sys::Object>() {
        let _ = js::then(&js::promise(js::get(&fonts, "ready")), |_| later(), |_| {});
    }
    let cb = Closure::<dyn FnMut()>::new(later).into_js_value();
    if let Ok(m) = MutationObserver::new(cb.unchecked_ref()) {
        let o = MutationObserverInit::new();
        o.set_subtree(true); o.set_child_list(true); o.set_character_data(true); o.set_attributes(true);
        o.set_attribute_filter(&js_sys::Array::of3(&js::s("hidden"), &js::s("class"), &js::s("aria-pressed")));
        let _ = m.observe_with_options(&by_id("app"), &o);
        let r = MutationObserverInit::new();
        r.set_attributes(true); r.set_attribute_filter(&js_sys::Array::of1(&js::s("data-skin")));
        let _ = m.observe_with_options(&doc().document_element().unwrap(), &r);
    }
    later();
}
