// Page helpers: find and build elements (text only, never HTML), listen for events, timers and downloads.
use js_sys::{Array, Function};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{
    Blob, BlobPropertyBag, Document, Element, Event, EventTarget, HtmlAnchorElement, HtmlDialogElement, HtmlElement,
    HtmlInputElement, HtmlSelectElement, Node, Url, Window,
};

pub fn win() -> Window { web_sys::window().unwrap() }
pub fn doc() -> Document { win().document().unwrap() }
pub fn opt_id(id: &str) -> Option<Element> { doc().get_element_by_id(id) }
pub fn by_id(id: &str) -> Element { opt_id(id).unwrap_or_else(|| panic!("missing #{id}")) }
pub fn hel(id: &str) -> HtmlElement { by_id(id).unchecked_into() }
pub fn inp(id: &str) -> HtmlInputElement { by_id(id).unchecked_into() }
pub fn sel(id: &str) -> HtmlSelectElement { by_id(id).unchecked_into() }
pub fn dlg(id: &str) -> HtmlDialogElement { by_id(id).unchecked_into() }
pub fn el(tag: &str) -> Element { doc().create_element(tag).unwrap() }
pub fn text(s: &str) -> web_sys::Text { doc().create_text_node(s) }
pub fn query(q: &str) -> Option<Element> { doc().query_selector(q).ok().flatten() }
pub fn query_all(root: &Element, q: &str) -> Vec<Element> {
    let l = root.query_selector_all(q).unwrap();
    (0..l.length()).filter_map(|i| l.item(i)).filter_map(|n| n.dyn_into::<Element>().ok()).collect()
}
pub fn query_all_doc(q: &str) -> Vec<Element> {
    let l = doc().query_selector_all(q).unwrap();
    (0..l.length()).filter_map(|i| l.item(i)).filter_map(|n| n.dyn_into::<Element>().ok()).collect()
}

/// Chainable element building: el("li").c("row").a("title", "x").t("text").k(&child)
pub trait B: AsRef<Element> + Sized {
    fn c(self, v: &str) -> Self { self.as_ref().set_class_name(v); self }
    fn a(self, k: &str, v: &str) -> Self { self.as_ref().set_attribute(k, v).unwrap(); self }
    fn t(self, v: &str) -> Self { self.as_ref().set_text_content(Some(v)); self }
    fn s(self, v: &str) -> Self { self.a("style", v) }
    fn k(self, n: &Node) -> Self { self.as_ref().append_child(n).unwrap(); self }
    fn x(self, v: &str) -> Self { self.as_ref().append_child(&text(v)).unwrap(); self }
    fn on(self, ev: &str, f: impl FnMut(Event) + 'static) -> Self { on(self.as_ref(), ev, f); self }
}
impl<T: AsRef<Element>> B for T {}

pub fn into<T: JsCast>(e: Element) -> T { e.unchecked_into() }
pub fn input(e: Element) -> HtmlInputElement { e.unchecked_into() }

/// The handler is released by the browser's garbage collector along with the element.
pub fn on(t: &EventTarget, ev: &str, f: impl FnMut(Event) + 'static) {
    let cb = Closure::<dyn FnMut(Event)>::new(f).into_js_value();
    t.add_event_listener_with_callback(ev, cb.unchecked_ref()).unwrap();
}
pub fn on_id(id: &str, ev: &str, f: impl FnMut(Event) + 'static) { on(&by_id(id), ev, f); }

pub fn hide(e: &Element, h: bool) { let _ = e.toggle_attribute_with_force("hidden", h); }
pub fn is_hidden(e: &Element) -> bool { e.has_attribute("hidden") }
pub fn pressed(e: &Element, p: bool) { e.set_attribute("aria-pressed", if p { "true" } else { "false" }).unwrap(); }
pub fn set_text(e: &Element, s: &str) { e.set_text_content(Some(s)); }
pub fn text_of(e: &Element) -> String { e.text_content().unwrap_or_default() }
pub fn clear(e: &Element) { e.set_text_content(Some("")); }
pub fn attr(e: &Element, k: &str) -> String { e.get_attribute(k).unwrap_or_default() }
pub fn kids(e: &Element) -> Vec<Element> {
    let c = e.children();
    (0..c.length()).filter_map(|i| c.item(i)).collect()
}
pub fn opt(value: &str, label: &str) -> Element { el("option").a("value", value).t(label) }
pub fn toggle_class(e: &Element, c: &str, on: bool) { let _ = e.class_list().toggle_with_force(c, on); }
pub fn set_style(e: &Element, k: &str, v: &str) { let _ = e.unchecked_ref::<HtmlElement>().style().set_property(k, v); }
pub fn focus(e: &Element) { let _ = e.unchecked_ref::<HtmlElement>().focus(); }
pub fn disabled(e: &Element) -> bool { e.has_attribute("disabled") }
pub fn set_disabled(e: &Element, d: bool) { let _ = e.toggle_attribute_with_force("disabled", d); }
pub fn set_title(e: &Element, t: &str) { e.unchecked_ref::<HtmlElement>().set_title(t); }
pub fn set_root_attr(k: &str, v: Option<&str>) {
    let r = doc().document_element().unwrap();
    match v { Some(v) => { let _ = r.set_attribute(k, v); } None => { let _ = r.remove_attribute(k); } }
}
pub fn root_attr(k: &str) -> Option<String> { doc().document_element().unwrap().get_attribute(k) }

// Timer ids as plain numbers: browsers use small integers, but test clocks hand out ids past the i32 range.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = setTimeout)]
    fn set_timeout_js(f: &JsValue, ms: i32) -> f64;
    #[wasm_bindgen(js_name = clearTimeout)]
    fn clear_timeout_js(id: f64);
}
pub fn timeout(ms: i32, f: impl FnOnce() + 'static) -> f64 { set_timeout_js(&Closure::once_into_js(f), ms) }
pub fn clear_timeout(id: f64) { clear_timeout_js(id); }
/// Plays a one-shot CSS animation class on `e` ("nope" shakes a field, "win" celebrates), restarting it if it is already running.
pub fn pulse(e: &Element, c: &str) {
    let _ = e.class_list().remove_1(c);
    let _ = e.unchecked_ref::<HtmlElement>().offset_width();
    let _ = e.class_list().add_1(c);
    let (e, c) = (e.clone(), c.to_string());
    timeout(700, move || { let _ = e.class_list().remove_1(&c); });
}
pub fn interval(ms: i32, f: impl FnMut() + 'static) {
    let cb = Closure::<dyn FnMut()>::new(f).into_js_value();
    win().set_interval_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), ms).unwrap();
}
pub fn raf(f: &Function) { let _ = win().request_animation_frame(f); }
pub fn func(f: impl FnMut(f64) + 'static) -> Function { Closure::<dyn FnMut(f64)>::new(f).into_js_value().unchecked_into() }

pub fn css_var(n: &str) -> String {
    let r = doc().document_element().unwrap();
    win().get_computed_style(&r).ok().flatten().map(|s| s.get_property_value(n).unwrap_or_default().trim().to_string()).unwrap_or_default()
}
/// The page zoom set for big screens (app.css). Positions measured on screen are divided by it before they are written back as CSS lengths.
pub fn zoom() -> f64 {
    win().document().and_then(|d| d.document_element()).and_then(|e| win().get_computed_style(&e).ok().flatten())
        .and_then(|c| c.get_property_value("zoom").ok()).and_then(|v| v.parse::<f64>().ok()).filter(|z| *z > 0.0).unwrap_or(1.0)
}
pub fn media(q: &str) -> bool { win().match_media(q).ok().flatten().map(|m| m.matches()).unwrap_or(false) }

/// Offer text as a file download. False when the browser refuses.
pub fn download(name: &str, mime: &str, content: &str) -> bool {
    let go = || -> Result<(), JsValue> {
        let parts = Array::of1(&JsValue::from_str(content));
        let o = BlobPropertyBag::new();
        o.set_type(mime);
        let blob = Blob::new_with_str_sequence_and_options(&parts, &o)?;
        let url = Url::create_object_url_with_blob(&blob)?;
        let a: HtmlAnchorElement = el("a").unchecked_into();
        a.set_href(&url);
        a.set_download(name);
        doc().body().unwrap().append_child(&a)?;
        a.click();
        a.remove();
        Ok(())
    };
    go().is_ok()
}

pub fn log_error(msg: &str) { web_sys::console::error_1(&JsValue::from_str(msg)); }
