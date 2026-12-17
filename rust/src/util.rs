// Dates, numbers and text helpers. Dates go through the browser's own Date so local time and day keys match the old app exactly.
use js_sys::{Date, Math, Object, Reflect};
use serde_json::Value;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = Date)]
    type LocalDate;
    #[wasm_bindgen(method, js_name = toLocaleDateString)]
    fn locale_date_opts(this: &LocalDate, locale: &JsValue, opts: &JsValue) -> String;
}

pub fn now() -> Date { Date::new_0() }
pub fn now_ms() -> f64 { Date::now() }

/// JavaScript's Math.round: halves go up, NaN stays NaN.
pub fn jround(x: f64) -> f64 {
    if !x.is_finite() { return x; }
    let f = x.floor();
    if x - f >= 0.5 { f + 1.0 } else { f }
}
/// Number.prototype.toFixed for the small values the app formats.
pub fn to_fixed(x: f64, d: usize) -> String {
    let p = 10f64.powi(d as i32);
    let v = jround(x * p) / p;
    let s = format!("{:.*}", d, v);
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') { s[1..].to_string() } else { s }
}
/// String(n) for a number.
pub fn ns(x: f64) -> String {
    if x.is_nan() { "NaN".into() } else if x == 0.0 { "0".into() } else if x.is_infinite() { if x > 0.0 { "Infinity".into() } else { "-Infinity".into() } } else { format!("{}", x) }
}
/// Number(v) for a string.
pub fn num_str(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() { return 0.0; }
    if t == "Infinity" || t == "+Infinity" { return f64::INFINITY; }
    if t == "-Infinity" { return f64::NEG_INFINITY; }
    if t.chars().any(|c| c.is_ascii_alphabetic() && c != 'e' && c != 'E') { return f64::NAN; }
    t.parse::<f64>().unwrap_or(f64::NAN)
}
/// Number(v) for a JSON value.
pub fn js_number(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => num_str(s),
        Some(Value::Bool(b)) => if *b { 1.0 } else { 0.0 },
        Some(Value::Null) => 0.0,
        _ => f64::NAN,
    }
}
/// JavaScript truthiness of a JSON value (missing counts as undefined).
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().map(|x| x != 0.0 && !x.is_nan()).unwrap_or(false),
        Some(Value::String(s)) => !s.is_empty(),
        _ => true,
    }
}

pub fn pad(n: f64) -> String { if n.is_finite() { format!("{:02}", n as i64) } else { "NaN".into() } }
pub fn dkey(d: &Date) -> String {
    if d.get_time().is_nan() { return "NaN-NaN-NaN".into(); }
    format!("{}-{}-{}", d.get_full_year(), pad((d.get_month() + 1) as f64), pad(d.get_date() as f64))
}
pub fn ymd(y: f64, m: f64, d: f64) -> Date {
    if y.is_finite() && m.is_finite() && d.is_finite() { Date::new_with_year_month_day(y as u32, m as i32, d as i32) } else { Date::new(&JsValue::from_f64(f64::NAN)) }
}
pub fn parse_key(k: &str) -> Date {
    let p: Vec<f64> = k.split('-').map(num_str).collect();
    let g = |i: usize| p.get(i).copied().unwrap_or(f64::NAN);
    ymd(g(0), g(1) - 1.0, g(2))
}
pub fn add_days(d: &Date, n: i32) -> Date {
    if d.get_time().is_nan() { return Date::new(&JsValue::from_f64(f64::NAN)); }
    Date::new_with_year_month_day(d.get_full_year(), d.get_month() as i32, d.get_date() as i32 + n)
}
pub fn day_idx(d: &Date) -> i32 { (d.get_day() as i32 + 6) % 7 }
pub fn monday_of(d: &Date) -> Date { add_days(d, -day_idx(d)) }
pub fn days_since(key: &str) -> f64 { jround((parse_key(&dkey(&now())).get_time() - parse_key(key).get_time()) / 86400000.0) }
pub fn today_key() -> String { dkey(&now()) }
pub fn iso_day(at: &str) -> String { dkey(&Date::new(&JsValue::from_str(at))) }
pub fn hm(d: &Date) -> String { format!("{}:{}", pad(d.get_hours() as f64), pad(d.get_minutes() as f64)) }

pub fn fmt_dur(sec: f64) -> String {
    if sec > 0.0 && sec < 60.0 { return "<1m".into(); }
    let h = (sec / 3600.0).floor();
    let m = ((sec % 3600.0) / 60.0).floor();
    if h != 0.0 && !h.is_nan() { format!("{}h {}m", ns(h), pad(m)) } else { format!("{}m", ns(m)) }
}
pub fn fmt_compact(sec: f64) -> String {
    if sec <= 0.0 { return "–".into(); }
    format!("{}:{}", ns((sec / 3600.0).floor()), pad(((sec % 3600.0) / 60.0).floor()))
}
pub fn fmt_clock(sec: f64) -> String {
    let h = (sec / 3600.0).floor();
    let m = ((sec % 3600.0) / 60.0).floor();
    let s = sec % 60.0;
    if h != 0.0 { format!("{}:{}:{}", ns(h), pad(m), pad(s)) } else { format!("{}:{}", pad(m), pad(s)) }
}
pub fn hhmm(m: i64) -> String { format!("{}:{}", pad((m / 60) as f64), pad((m % 60) as f64)) }

/// toLocaleDateString(undefined, opts)
pub fn ldate(d: &Date, opts: &[(&str, &str)]) -> String {
    let o = Object::new();
    for (k, v) in opts { let _ = Reflect::set(&o, &JsValue::from_str(k), &JsValue::from_str(v)); }
    use wasm_bindgen::JsCast;
    d.unchecked_ref::<LocalDate>().locale_date_opts(&JsValue::UNDEFINED, &o)
}

pub fn rand() -> f64 { Math::random() }
pub fn uid() -> String {
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut n = now_ms() as u64;
    let mut head = Vec::new();
    while n > 0 { head.push(D[(n % 36) as usize]); n /= 36; }
    head.reverse();
    let mut s = String::from_utf8(head).unwrap();
    for _ in 0..5 { s.push(D[(rand() * 36.0) as usize % 36] as char); }
    s
}

/// A number from the page address, like ?hour=14 or ?outfit=100 (digits, optionally with a decimal part).
pub fn query_num(search: &str, key: &str, decimals: bool) -> Option<f64> {
    let s = query_raw(search, key)?;
    let mut end = 0;
    let b = s.as_bytes();
    while end < b.len() && b[end].is_ascii_digit() { end += 1; }
    if end == 0 { return None; }
    if decimals && end < b.len() && b[end] == b'.' {
        let mut e2 = end + 1;
        while e2 < b.len() && b[e2].is_ascii_digit() { e2 += 1; }
        if e2 > end + 1 { end = e2; }
    }
    s[..end].parse().ok()
}
pub fn query_word(search: &str, key: &str) -> Option<String> {
    let s = query_raw(search, key)?;
    let w: String = s.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    if w.is_empty() { None } else { Some(w) }
}
fn query_raw<'a>(search: &'a str, key: &str) -> Option<&'a str> {
    for sep in ['?', '&'] {
        let pat = format!("{}{}=", sep, key);
        if let Some(i) = search.find(&pat) { return Some(&search[i + pat.len()..]); }
    }
    None
}
