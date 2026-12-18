// Calling into plain JavaScript objects whose shape web-sys does not describe (Firebase, element animations):
// read a property, call a method, build an object, and wait on a promise.
use js_sys::{Array, Function, Object, Promise, Reflect};
use wasm_bindgen::{prelude::*, JsCast};

pub fn get(o: &JsValue, k: &str) -> JsValue { Reflect::get(o, &JsValue::from_str(k)).unwrap_or(JsValue::UNDEFINED) }
pub fn set(o: &JsValue, k: &str, v: &JsValue) { let _ = Reflect::set(o, &JsValue::from_str(k), v); }
pub fn s(v: &str) -> JsValue { JsValue::from_str(v) }

/// o.method(...args); undefined if there is no such method or it throws.
pub fn call(o: &JsValue, method: &str, args: &[JsValue]) -> JsValue {
    let Ok(f) = get(o, method).dyn_into::<Function>() else { return JsValue::UNDEFINED };
    f.apply(o, &args.iter().collect::<Array>()).unwrap_or(JsValue::UNDEFINED)
}
/// new o[name](...args)
pub fn construct(o: &JsValue, name: &str, args: &[JsValue]) -> JsValue {
    let Ok(f) = get(o, name).dyn_into::<Function>() else { return JsValue::UNDEFINED };
    Reflect::construct(&f, &args.iter().collect::<Array>()).unwrap_or(JsValue::UNDEFINED)
}
pub fn obj(pairs: &[(&str, JsValue)]) -> JsValue {
    let o = Object::new();
    for (k, v) in pairs { set(&o, k, v); }
    o.into()
}
pub fn promise(v: JsValue) -> Promise { v.dyn_into::<Promise>().unwrap_or_else(|v| Promise::resolve(&v)) }
/// p.then(ok, fail), with Rust closures.
pub fn then(p: &Promise, ok: impl FnOnce(JsValue) + 'static, fail: impl FnOnce(JsValue) + 'static) -> Promise {
    promise(call(p, "then", &[once(ok).into(), once(fail).into()]))
}
/// A JavaScript function that runs f once.
pub fn once<R: wasm_bindgen::convert::IntoWasmAbi + 'static>(f: impl FnOnce(JsValue) -> R + 'static) -> Function where R: wasm_bindgen::describe::WasmDescribe {
    Closure::once(f).into_js_value().unchecked_into()
}
/// p.catch(f)
pub fn catch(p: &Promise, f: impl FnOnce(JsValue) + 'static) -> Promise { promise(call(p, "catch", &[once(f).into()])) }
/// p.catch(f) where f returns a value or a promise to chain on.
pub fn recover(p: &Promise, f: impl FnOnce(JsValue) -> JsValue + 'static) -> Promise { promise(call(p, "catch", &[once(f).into()])) }
/// p.then(f) where f returns a value or a promise to chain on.
pub fn chain(p: &Promise, f: impl FnOnce(JsValue) -> JsValue + 'static) -> Promise {
    promise(call(p, "then", &[once(f).into()]))
}
pub fn rejected(msg: &str) -> JsValue { Promise::reject(&s(msg)).into() }
