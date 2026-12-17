// Right bar: session aquarium, week map, bonsai, topic garden, pocket zoo, break buddy, Up next and the daily goal;
// the moon blob in the left sidebar; focus sounds and the timer chime.
use crate::prelude::*;
use std::collections::HashMap;
use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, CanvasRenderingContext2d as Ctx, GainNode, HtmlCanvasElement};

/* ---------- sprites (precomputed from sprites.js, which ascii-animals.html still uses) ---------- */
struct Sprite { name: String, pal: Vec<String>, w: f64, h: f64, cells: Vec<Vec<(f64, f64, u8, f64)>> }
thread_local! { static SPRITES: HashMap<String, Sprite> = load_sprites(); }
fn load_sprites() -> HashMap<String, Sprite> {
    let v: serde_json::Value = serde_json::from_str(include_str!("sprites.json")).unwrap();
    v.as_object().unwrap().iter().map(|(k, s)| (k.clone(), Sprite {
        name: s["name"].as_str().unwrap().into(), pal: s["pal"].as_array().unwrap().iter().map(|p| p.as_str().unwrap().to_string()).collect(),
        w: s["w"].as_f64().unwrap(), h: s["h"].as_f64().unwrap(),
        cells: s["cells"].as_array().unwrap().iter().map(|f| f.as_array().unwrap().iter().map(|c| (c[0].as_f64().unwrap(), c[1].as_f64().unwrap(), c[2].as_u64().unwrap() as u8, c[3].as_f64().unwrap())).collect()).collect(),
    })).collect()
}
fn sprite_name(k: &str) -> String { SPRITES.with(|m| m.get(k).map(|s| s.name.clone()).unwrap_or_default()) }

/* ---------- canvas helpers ---------- */
fn fit(id: &str) -> (Ctx, f64, f64) {
    let cv: HtmlCanvasElement = into(by_id(id));
    let d = win().device_pixel_ratio().min(2.0);
    let d = if d > 0.0 { d } else { 1.0 };
    let (w, h) = (cv.client_width() as f64, cv.client_height() as f64);
    let (pw, ph) = (jround(w * d) as u32, jround(h * d) as u32);
    if cv.width() != pw || cv.height() != ph { cv.set_width(pw); cv.set_height(ph); }
    let c: Ctx = cv.get_context("2d").unwrap().unwrap().unchecked_into();
    let _ = c.set_transform(d, 0.0, 0.0, d, 0.0, 0.0);
    c.clear_rect(0.0, 0.0, w, h);
    (c, w, h)
}
fn fr(c: &Ctx, col: &str, x: f64, y: f64, w: f64, h: f64) { c.set_fill_style_str(col); c.fill_rect(x, y, w, h); }
fn r(x: f64) -> f64 { jround(x) }
fn rng(seed: i64) -> impl FnMut() -> f64 { let mut s = seed; move || { s = (s * 16807) % 2147483647; (s - 1) as f64 / 2147483646.0 } }
fn mix(a: [f64; 3], b: [f64; 3], u: f64) -> [f64; 3] { [r(a[0] + (b[0] - a[0]) * u), r(a[1] + (b[1] - a[1]) * u), r(a[2] + (b[2] - a[2]) * u)] }
fn rgb(a: [f64; 3]) -> String { format!("rgb({},{},{})", ns(a[0]), ns(a[1]), ns(a[2])) }

/* ---------- state of the moving pictures ---------- */
struct Fish { x: f64, y: f64, dir: f64, sp: f64, ph: f64, size: f64, col: usize, label: String, bx: Option<(f64, f64, f64, f64)> }
struct Leaf { x: f64, y: f64, c: &'static str, hf: f64, edge: bool, ph: f64 }
struct Petal { x: f64, y: f64, vx: f64, c: &'static str, ph: f64, life: f64, landed: bool }
struct Streak { x: f64, y: f64, len: f64 }
struct Tree { cols: f64, rows: f64, gy: f64, cx: f64, px: Vec<(f64, f64, &'static str)>, leaves: Vec<Leaf>, petals: Vec<Petal>, streaks: Vec<Streak> }
struct Bloom { name: &'static str, col: &'static str, n: usize, avg: f64, conf: usize }
struct Shape { g: Vec<Vec<i32>>, tw: i32, th: i32, ex: [i32; 2], ey: i32 }
struct Blob { x: Option<f64>, from: f64, tx: f64, t0: f64, mode: &'static str, until: f64, dir: f64, arrive: f64, hc: f64, hrs: f64 }
struct Side {
    fish: Vec<(String, Fish)>, colours: HashMap<String, String>, tree: Option<Tree>, goal_frac: f64, garden: Vec<Bloom>, buddy: String, buddy_cycle: f64,
    blob: Blob, shapes: HashMap<String, std::rc::Rc<Shape>>,
}
static SIDE: G<Side> = G::new();
fn sd<R>(f: impl FnOnce(&mut Side) -> R) -> R { f(&mut SIDE.get_mut()) }
fn colour(s: &Side, k: &str) -> String { s.colours.get(k).cloned().unwrap_or_default() }

pub fn init() {
    SIDE.put(Some(Side {
        fish: vec![], colours: HashMap::new(), tree: None, goal_frac: 0.0, garden: vec![], buddy: String::new(), buddy_cycle: -1.0,
        blob: Blob { x: None, from: 0.0, tx: 0.0, t0: 0.0, mode: "idle", until: 0.0, dir: 1.0, arrive: 0.0, hc: 0.0, hrs: 0.0 }, shapes: HashMap::new(),
    }));
    SND.put(Some(Snd { kind: "off".into(), srcs: vec![], gain: None, token: 0, samples: HashMap::new() }));
}
fn reduce_motion() -> bool { lm(|l| l.reduce_motion) }

/* ---------- tooltips ---------- */
pub fn show_tip(t: &str, x: f64, y: f64) {
    let tp = hel("tip");
    tp.set_text_content(Some(t));
    tp.set_hidden(false);
    let iw = win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    let ih = win().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    let _ = tp.style().set_property("left", &format!("{}px", ns((x + 12.0).min(iw - tp.offset_width() as f64 - 8.0).max(8.0))));
    let _ = tp.style().set_property("top", &format!("{}px", ns((y + 16.0).min(ih - tp.offset_height() as f64 - 8.0))));
}
pub fn hide_tip() { hide(&by_id("tip"), true); }

pub fn render_side() {
    let mut cols = HashMap::new();
    for i in 1..=6 { cols.insert(i.to_string(), css_var(&format!("--subj-{i}"))); }
    cols.insert("ink".into(), css_var("--text-3"));
    cols.insert("line".into(), css_var("--separator"));
    cols.insert("accent".into(), css_var("--accent"));
    sd(|s| s.colours = cols);
    render_week_map(); sync_fish(); render_up_next(); render_goal(); render_zoo_note(); render_sound(); study::update_clock();
    if reduce_motion() { draw_side(0.0, false); if hel("blob").offset_parent().is_some() { draw_blob(0.0); } }
}

/// Week map: five weeks of tiles, brighter the more you studied that day.
fn render_week_map() {
    let bx = by_id("wmap");
    clear(&bx);
    for n in DAY_NAMES { let _ = bx.append_child(&el("span").c("wday").t(&n[..1]).a("aria-hidden", "true")); }
    let (nw, today) = (now(), today_key());
    let start = add_days(&monday_of(&nw), -28);
    let mut tot: HashMap<String, f64> = HashMap::new();
    let mut cnt: HashMap<String, usize> = HashMap::new();
    for x in &st().sessions { let k = study::session_day(x); *tot.entry(k.clone()).or_insert(0.0) += x.seconds; *cnt.entry(k).or_insert(0) += 1; }
    for i in 0..35 {
        let d = add_days(&start, i);
        let k = dkey(&d);
        let (sec, n, future) = (tot.get(&k).copied().unwrap_or(0.0), cnt.get(&k).copied().unwrap_or(0), k > today);
        let lvl = if sec == 0.0 { 0 } else if sec < 1800.0 { 1 } else if sec < 3600.0 { 2 } else if sec < 7200.0 { 3 } else { 4 };
        let label = format!("{}{}", ldate(&d, &[("weekday", "short"), ("day", "numeric"), ("month", "short")]),
            if future { String::new() } else { format!(" · {}", if sec > 0.0 { format!("{} · {}{}", fmt_dur(sec), n, if n == 1 { " session" } else { " sessions" }) } else { "no study".into() }) });
        let t = el("span").c(&format!("wtile l{}{}{}", lvl, if k == today { " today" } else { "" }, if future { " future" } else { "" })).a("role", "img").a("aria-label", &label).a("tabindex", if future { "-1" } else { "0" });
        { let l = label.clone(); on(&t, "mousemove", move |e| { let m: web_sys::MouseEvent = e.unchecked_into(); show_tip(&l, m.client_x() as f64, m.client_y() as f64); }); }
        on(&t, "mouseleave", |_| hide_tip());
        { let (l, t2) = (label.clone(), t.clone()); on(&t, "focus", move |_| { let rc = t2.get_bounding_client_rect(); show_tip(&l, rc.left(), rc.bottom()); }); }
        on(&t, "blur", |_| hide_tip());
        let _ = bx.append_child(&t);
    }
}

/* Aquarium: one fish per session this week, in its subject's colour; longer sessions make bigger fish. */
const FISH: [[&str; 5]; 2] = [["...xx..", "x.xxxxx", "xxxxxex", "x.xxxxx", "...xx.."], ["x..xx..", ".xxxxxx", "xxxxxex", ".xxxxxx", "x..xx.."]];
fn sync_fish() {
    let ws = dkey(&monday_of(&now()));
    let s = st();
    let mut old = sd(|x| std::mem::take(&mut x.fish));
    let mut keep = vec![];
    for x in &s.sessions {
        if study::session_day(x) < ws { continue; }
        let sj = s.subject(&x.subject_id);
        let ac = s.activity(&x.activity_id);
        let mut f = match old.iter().position(|o| o.0 == x.id) { Some(i) => old.remove(i).1, None => Fish { x: rand() * 200.0, y: 10.0 + rand() * 60.0, dir: if rand() < 0.5 { -1.0 } else { 1.0 }, sp: 0.25 + rand() * 0.35, ph: rand() * 6.0, size: 2.0, col: 0, label: String::new(), bx: None } };
        f.size = if x.seconds < 1200.0 { 2.0 } else if x.seconds < 2700.0 { 3.0 } else { 4.0 };
        f.col = sj.map(|v| (v.c % 6.0) as usize + 1).unwrap_or(0);
        f.label = format!("{} · {} · {} · {}", sj.map(|v| v.name.as_str()).unwrap_or("Removed subject"), ac.map(|v| v.name.as_str()).unwrap_or("Removed activity"), fmt_dur(x.seconds), ldate(&js_sys::Date::new(&x.at.as_str().into()), &[("weekday", "short")]));
        keep.push((x.id.clone(), f));
    }
    hide(&by_id("tank-empty"), !keep.is_empty());
    sd(|x| x.fish = keep);
}
fn draw_tank(sx: &mut Side, t: f64, mv: bool) {
    let (c, w, h) = fit("tank");
    let tt = 3.0;
    let sand = h - 8.0;
    let mut x = 0.0;
    while x < w { let i = (x / tt) as i64; fr(&c, if i % 2 != 0 { "#A8844F" } else { "#C9A46A" }, x, sand + if i % 3 != 0 { 2.0 } else { 0.0 }, tt, h); x += tt; }   // dithered sand
    for (i, p) in [0.15, 0.55, 0.85].iter().enumerate() {   // swaying weed
        for j in 0..(6 + i * 2) {
            let jf = j as f64;
            fr(&c, if j % 2 != 0 { "#2ED6A0" } else { "#1F9E78" }, r(w * p + (t / 700.0 + jf * 0.6 + i as f64).sin() * jf * 0.45), sand - (jf + 1.0) * tt, tt, tt);
        }
    }
    for b in 0..4 {   // bubbles
        let bf = b as f64;
        let by = sand - ((t / 22.0 + bf * 37.0) % sand);
        fr(&c, "rgba(160, 220, 255, 0.55)", r(w * (0.2 + bf * 0.2) + (t / 300.0 + bf).sin() * 2.0), r(by), 2.0, 2.0);
    }
    let ink = colour(sx, "ink");
    let cols = sx.colours.clone();
    for (_, f) in sx.fish.iter_mut() {
        let (s, fw, fh) = (f.size, 7.0 * f.size, 5.0 * f.size);
        if mv {
            f.x += f.dir * f.sp;
            if f.x < 2.0 { f.x = 2.0; f.dir = 1.0; }
            if f.x > w - fw - 2.0 { f.x = w - fw - 2.0; f.dir = -1.0; }
            if rand() < 0.002 { f.dir = -f.dir; }
        }
        f.y = f.y.max(4.0).min(sand - fh - 2.0);
        let fy = f.y + (t / 600.0 + f.ph).sin() * 2.0;
        let rows = FISH[((t / 260.0 + f.ph).floor() as i64).rem_euclid(2) as usize];
        f.bx = Some((f.x, fy, fw, fh));
        let fc = cols.get(&f.col.to_string()).filter(|v| f.col > 0 && !v.is_empty()).cloned().unwrap_or_else(|| ink.clone());
        for (ry, row) in rows.iter().enumerate() {
            let b = row.as_bytes();
            for rx in 0..7 {
                let ch = b[if f.dir > 0.0 { rx } else { 6 - rx }];
                if ch == b'.' { continue; }
                fr(&c, if ch == b'e' { "#0B0F1C" } else { &fc }, r(f.x + rx as f64 * s), r(fy + ry as f64 * s), s, s);
            }
        }
    }
}

/* Bonsai: an orange sakura in a clay pot; canopy sways with the wind and petals blow away. */
const PETAL: [&str; 5] = ["#B8461F", "#E8622C", "#FF8A3D", "#FFB061", "#FFD7A0"];
fn build_tree(cols: f64, rows: f64) -> Tree {
    let mut rn = rng(7);
    let (cx, gy) = ((cols / 2.0).floor(), rows - 3.0);
    let mut px: Vec<(f64, f64, &'static str)> = vec![];
    let mut leaves = vec![];
    let mut dot = |px: &mut Vec<(f64, f64, &'static str)>, x: f64, y: f64, c: &'static str| px.push((r(x), r(y), c));
    let limb = |px: &mut Vec<(f64, f64, &'static str)>, dot: &mut dyn FnMut(&mut Vec<(f64, f64, &'static str)>, f64, f64, &'static str), a: [f64; 2], b: [f64; 2], ctl: [f64; 2], w0: f64, w1: f64| {   // a curved branch, thick to thin
        for i in 0..=40 {
            let u = i as f64 / 40.0;
            let x = (1.0 - u) * (1.0 - u) * a[0] + 2.0 * (1.0 - u) * u * ctl[0] + u * u * b[0];
            let y = (1.0 - u) * (1.0 - u) * a[1] + 2.0 * (1.0 - u) * u * ctl[1] + u * u * b[1];
            let wd = w0 + (w1 - w0) * u;
            let mut k = -wd / 2.0;
            while k <= wd / 2.0 { dot(px, x + k, y, if k < -wd / 2.0 + 1.0 { "#8A5638" } else if k > wd / 2.0 - 1.0 { "#3E2418" } else { "#5E3824" }); k += 1.0; }
        }
    };
    // pot, soil and moss
    for y in 0..6 {
        let yf = y as f64;
        let mut x = -12 + y / 2;
        while x <= 12 - y / 2 { dot(&mut px, cx + x as f64, gy - 6.0 + yf, if y == 0 { "#B5653F" } else if x as f64 > 8.0 - yf / 2.0 { "#5E2E1C" } else { "#8C4A2F" }); x += 1; }
    }
    for x2 in -11..=11 { let c = if rn() < 0.35 { "#5E8C3A" } else { "#3B2416" }; dot(&mut px, cx + x2 as f64, gy - 7.0, c); }
    limb(&mut px, &mut dot, [cx, gy - 7.0], [cx + 2.0, gy - 30.0], [cx - 12.0, gy - 18.0], 5.0, 2.5);   // trunk
    limb(&mut px, &mut dot, [cx - 5.0, gy - 15.0], [cx - 18.0, gy - 21.0], [cx - 12.0, gy - 14.0], 2.5, 1.0);
    limb(&mut px, &mut dot, [cx + 1.0, gy - 23.0], [cx + 14.0, gy - 27.0], [cx + 8.0, gy - 22.0], 2.0, 1.0);
    limb(&mut px, &mut dot, [cx + 2.0, gy - 29.0], [cx - 2.0, gy - 37.0], [cx + 3.0, gy - 34.0], 2.0, 1.0);
    limb(&mut px, &mut dot, [cx + 1.0, gy - 27.0], [cx - 10.0, gy - 31.0], [cx - 4.0, gy - 27.0], 1.5, 1.0);
    for cl in [[cx - 19.0, gy - 24.0, 7.0, 4.5], [cx + 15.0, gy - 30.0, 7.5, 4.5], [cx - 2.0, gy - 41.0, 9.0, 5.5], [cx - 11.0, gy - 34.0, 6.0, 4.0], [cx + 7.0, gy - 37.0, 6.0, 4.0]] {
        let mut yy = -cl[3] - 1.0;
        while yy <= cl[3] + 1.0 {
            let mut xx = -cl[2] - 1.0;
            while xx <= cl[2] + 1.0 {
                let d = (xx * xx) / (cl[2] * cl[2]) + (yy * yy) / (cl[3] * cl[3]) + (rn() - 0.5) * 0.45;
                if d > 1.0 || rn() < 0.06 { xx += 1.0; continue; }
                let shade = jround(2.0 - yy / cl[3] * 1.3 - xx / cl[2] * 0.5 + (rn() - 0.5) * 1.4).min(4.0).max(0.0) as usize;
                let c = if rn() < 0.04 { "#FFE9D2" } else { PETAL[shade] };
                leaves.push(Leaf { x: cl[0] + xx, y: cl[1] + yy, c, hf: ((gy - (cl[1] + yy)) / 42.0).min(1.0), edge: d > 0.65, ph: rn() * 6.0 });
                xx += 1.0;
            }
            yy += 1.0;
        }
    }
    Tree { cols, rows, gy, cx, px, leaves, petals: vec![], streaks: vec![] }
}
fn wind(t: f64) -> f64 { let g = (t / 5200.0).sin().max(0.0).powi(6) * 1.6; 0.45 * (t / 2300.0).sin() + 0.3 * (t / 870.0 + 1.3).sin() + g }
fn draw_tree(sx: &mut Side, t: f64, mv: bool) {
    let (c, w, h) = fit("tree");
    let tt = (h / 54.0).floor().min(4.0).max(2.0);
    let (cols, rows) = ((w / tt).floor(), (h / tt).floor());
    if sx.tree.as_ref().map(|x| x.cols != cols || x.rows != rows).unwrap_or(true) { sx.tree = Some(build_tree(cols, rows)); }
    let (line, ink, bloom) = (colour(sx, "line"), colour(sx, "ink"), 0.4 + 0.6 * sx.goal_frac);
    let tr = sx.tree.as_mut().unwrap();
    let wv = wind(t);
    let ox = (w - cols * tt) / 2.0;
    draw_sky(&c, w, h, tt, t);
    fr(&c, "#2B1D16", 0.0, (tr.gy + 1.0) * tt, w, h);   // table
    fr(&c, &line, 0.0, (tr.gy + 1.0) * tt, w, 1.0);    // table line
    for p in &tr.px { fr(&c, p.2, ox + p.0 * tt, p.1 * tt, tt, tt); }
    for l in &tr.leaves {   // canopy fills out as the daily goal is reached
        if l.ph / 6.0 > bloom { continue; }
        let dx = wv * l.hf.powf(1.3) * 2.4 * tt + if l.edge { (t / 260.0 + l.ph).sin() * 0.6 } else { 0.0 };
        fr(&c, l.c, r(ox + l.x * tt + dx), l.y * tt, tt, tt);
    }
    if mv {
        if tr.petals.len() < 70 && rand() < 0.18 + wv.max(0.0) * 0.25 && !tr.leaves.is_empty() {
            let src = &tr.leaves[(rand() * tr.leaves.len() as f64) as usize];
            tr.petals.push(Petal { x: src.x, y: src.y, vx: 0.0, c: src.c, ph: rand() * 6.0, life: 1.0, landed: false });
        }
        if tr.streaks.len() < 3 && wv.abs() > 0.55 && rand() < 0.03 {
            tr.streaks.push(Streak { x: if wv > 0.0 { -8.0 } else { cols + 8.0 }, y: 4.0 + rand() * (tr.gy - 12.0), len: 4.0 + (rand() * 6.0).floor() });
        }
    }
    let (gy, tcx, trows) = (tr.gy, tr.cx, tr.rows);
    tr.petals.retain_mut(|p| {
        if mv {
            if !p.landed {
                p.vx += (wv * 0.22 - p.vx) * 0.04;
                p.x += p.vx + (t / 240.0 + p.ph).sin() * 0.04;
                p.y += 0.12 + (t / 310.0 + p.ph).sin() * 0.03;
                if p.y >= gy && (p.x - tcx).abs() < cols * 0.48 { p.y = gy; p.landed = true; }
            } else { p.life -= 0.006; }
        }
        c.set_global_alpha(p.life.max(0.0));
        fr(&c, p.c, r(ox + p.x * tt), r(p.y * tt), if (t / 200.0 + p.ph).sin() > 0.3 { tt } else { tt * 0.6 }, tt * 0.75);
        c.set_global_alpha(1.0);
        p.life > 0.0 && p.x > -2.0 && p.x < cols + 2.0 && p.y < trows
    });
    tr.streaks.retain_mut(|s| {   // gusts drawn as faint lines
        if mv { s.x += wv * 0.9; }
        c.set_global_alpha(0.35);
        fr(&c, &ink, ox + s.x * tt, s.y * tt + tt / 2.0, s.len * tt, 1.0);
        c.set_global_alpha(1.0);
        s.x > -12.0 && s.x < cols + 12.0
    });
}

/* Sky behind the bonsai follows the real clock: night, dawn, day, sunset. */
type Pair = [[f64; 3]; 2];
const NIGHT: Pair = [[11.0, 18.0, 48.0], [27.0, 36.0, 71.0]];
const DAWN: Pair = [[43.0, 47.0, 94.0], [242.0, 169.0, 122.0]];
const DAY: Pair = [[79.0, 134.0, 240.0], [191.0, 224.0, 255.0]];
const DUSK: Pair = [[58.0, 42.0, 94.0], [255.0, 154.0, 90.0]];
const SKY: [(f64, Pair); 8] = [(0.0, NIGHT), (5.0, NIGHT), (6.5, DAWN), (9.0, DAY), (16.0, DAY), (18.0, DUSK), (20.0, NIGHT), (24.0, NIGHT)];
fn sky_at(h: f64) -> ([f64; 3], [f64; 3]) {
    for i in 0..SKY.len() - 1 {
        if h >= SKY[i].0 && h <= SKY[i + 1].0 {
            let u = (h - SKY[i].0) / (SKY[i + 1].0 - SKY[i].0);
            return (mix(SKY[i].1[0], SKY[i + 1].1[0], u), mix(SKY[i].1[1], SKY[i + 1].1[1], u));
        }
    }
    (NIGHT[0], NIGHT[1])
}
fn search() -> String { win().location().search().unwrap_or_default() }
fn hour_now() -> f64 {
    if let Some(h) = query_num(&search(), "hour", true) { return h.min(23.99); }   // ?hour=14 previews a time of day
    let d = now();
    d.get_hours() as f64 + d.get_minutes() as f64 / 60.0
}
fn draw_sky(c: &Ctx, w: f64, h: f64, tt: f64, t: f64) {
    let hr = hour_now();
    let (top, bot) = sky_at(hr);
    let band = tt * 3.0;
    let n = (h / band).ceil() as i64;
    for i in 0..n { fr(c, &rgb(mix(top, bot, if n > 1 { i as f64 / (n - 1) as f64 } else { 0.0 })), 0.0, i as f64 * band, w, band + 1.0); }
    let dark = hr < 6.0 || hr >= 19.5;
    if dark || hr < 7.0 || hr > 19.0 {   // stars at night, fading at the edges
        let mut rn = rng(11);
        let fade = if dark { 1.0 } else if hr < 7.0 { 7.0 - hr } else { 19.5 - hr };
        for k in 0..22 {
            let sx = (rn() * w / tt).floor() * tt;
            let sy = (rn() * h * 0.5 / tt).floor() * tt;
            let tw = 0.5 + 0.5 * (t / 700.0 + k as f64 * 2.1).sin();
            fr(c, &format!("rgba(255, 244, 220,{})", to_fixed(fade.max(0.0).min(1.0) * (0.25 + 0.6 * tw), 2)), sx, sy, tt, tt);
        }
    }
    let pi = std::f64::consts::PI;
    if !dark {   // sun crosses the sky from 6:00 to 19:30
        let p = (hr - 6.0) / 13.5;
        let (x, y) = (w * (0.1 + 0.8 * p), h * 0.58 - (p * pi).sin() * h * 0.45);
        c.set_fill_style_str(if p < 0.1 || p > 0.9 { "#FF9A5A" } else { "#FFD27A" });
        for sy in -3..=3 { for sx in -3..=3 { if sx * sx + sy * sy <= 10 { c.fill_rect(r(x / tt) * tt + sx as f64 * tt, r(y / tt) * tt + sy as f64 * tt, tt, tt); } } }
    } else {   // crescent moon from 19:30 to 6:00
        let p = ((hr + 24.0 - 19.5) % 24.0) / 10.5;
        let (x, y) = (w * (0.1 + 0.8 * p), h * 0.52 - (p * pi).sin() * h * 0.4);
        c.set_fill_style_str("rgba(255, 228, 190, 0.85)");
        for my in -4i32..=4 { for mx in -4i32..=4 { if mx * mx + my * my <= 17 && (mx - 2) * (mx - 2) + (my + 1) * (my + 1) > 12 { c.fill_rect(r(x / tt) * tt + mx as f64 * tt, r(y / tt) * tt + my as f64 * tt, tt, tt); } } }
    }
    if hr > 7.5 && hr < 18.0 {   // two slow clouds by day
        c.set_fill_style_str("rgba(255, 255, 255, 0.7)");
        for k in 0..2 {
            let kf = k as f64;
            let cx = ((t / 90.0 + kf * w * 0.55) % (w + 90.0)) - 60.0;
            let cy = r((h * (0.2 + kf * 0.17)) / tt) * tt;
            c.fill_rect(cx + tt, cy, tt * 6.0, tt); c.fill_rect(cx, cy + tt, tt * 8.0, tt); c.fill_rect(cx + tt * 2.0, cy - tt, tt * 3.0, tt);
        }
    }
}

/* ---------- pocket zoo and break buddy: animals unlocked by total study time (never reset, no streaks) ---------- */
const ZOO: [(&str, f64); 7] = [("butterfly", 0.5), ("jellyfish", 2.0), ("frog", 5.0), ("crab", 10.0), ("koi", 20.0), ("dragonfly", 35.0), ("crane", 50.0)];
fn step(k: &str) -> f64 { match k { "butterfly" => 70.0, "jellyfish" => 130.0, "dragonfly" => 50.0, "koi" => 100.0, "frog" => 500.0, "crane" => 100.0, "crab" => 400.0, _ => 100.0 } }   // ms per animation frame
const TIPS: [&str; 6] = ["Look at something far away for 20 seconds.", "Drink some water.", "Stand up and stretch.", "Roll your shoulders back and unclench your jaw.", "Take five slow breaths.", "Walk to another room and back."];
fn total_hours() -> f64 { st().sessions.iter().map(|x| x.seconds).sum::<f64>() / 3600.0 }
fn unlocked_keys() -> Vec<&'static str> { let h = total_hours(); ZOO.iter().filter(|z| h >= z.1).map(|z| z.0).collect() }
/// Animals whose threshold this session just crossed.
pub fn newly_unlocked(sec: f64) -> Vec<String> {
    let after = total_hours();
    let before = after - sec / 3600.0;
    ZOO.iter().filter(|z| before < z.1 && after >= z.1).map(|z| sprite_name(z.0)).collect()
}
fn draw_sprite(c: &Ctx, key: &str, x: f64, y: f64, s: f64, frame: f64, dir: f64, locked: bool) {
    SPRITES.with(|m| {
        let Some(sp) = m.get(key) else { return };
        let cells = &sp.cells[(frame.max(0.0) as usize) % sp.cells.len()];
        let (w, h, gap) = (sp.w * s, sp.h * s, if s >= 3.0 { 1.0 } else { 0.0 });
        for q in cells {
            let cx = if dir < 0.0 { sp.w - 1.0 - q.0 } else { q.0 };
            let col = if locked { "rgba(150, 165, 205, 0.3)" } else {
                let i = match q.2 { 3 => 5, 2 => 0, 1 => 4, 4 => 3, _ => jround(1.2 + q.3 * 2.2).min(4.0).max(1.0) as usize };
                &sp.pal[i]
            };
            fr(c, col, r(x - w / 2.0 + cx * s), r(y - h / 2.0 + q.1 * s), s - gap, s - gap);
        }
    });
}
fn draw_zoo(sx: &Side, t: f64) {
    let (c, w, h) = fit("zoo");
    let (hrs, cw, ch) = (total_hours(), w / 4.0, h / 2.0);
    c.set_font("500 10px ui-monospace, Consolas, monospace");
    c.set_text_align("center");
    let ink = colour(sx, "ink");
    for (i, z) in ZOO.iter().enumerate() {
        let (col, row) = ((i % 4) as f64, (i / 4) as f64);
        let (cx, cy, open) = (cw * (col + 0.5), ch * (row + 0.5) - 6.0, hrs >= z.1);
        let (sw, sh, name) = SPRITES.with(|m| { let s = &m[z.0]; (s.w, s.h, s.name.clone()) });
        let s = (cw * 0.9 / sw).min(ch * 0.5 / sh).floor().max(1.0);
        draw_sprite(&c, z.0, cx, cy + if open { (t / 700.0 + i as f64).sin() * 2.0 } else { 0.0 }, s, if open { (t / step(z.0)).floor() } else { 0.0 }, 1.0, !open);
        c.set_fill_style_str(&ink);
        let _ = c.fill_text(&if open { name } else { format!("{}h", ns(z.1)) }, cx, cy + sh * s / 2.0 + 14.0);
    }
}
fn render_zoo_note() { set_text(&by_id("zoo-note"), &format!("{} of {} unlocked · {} studied in total", unlocked_keys().len(), ZOO.len(), fmt_dur(jround(total_hours() * 3600.0)))); }

/// Break buddy: during a running Pomodoro break, an animal keeps you company and suggests something to do.
fn on_break() -> bool { let s = st(); s.timer.mode == "pomodoro" && s.timer.phase != "focus" && s.timer.running }
fn render_buddy(txt: &str) {
    let bx = by_id("buddy");
    let show = on_break();
    hide(&bx, !show);
    if !show { sd(|s| s.buddy_cycle = -1.0); return; }
    let (cycle, phase) = { let s = st(); (s.timer.cycle, s.timer.phase.clone()) };
    if sd(|s| s.buddy_cycle != cycle) {
        let mut pool = unlocked_keys();
        if pool.is_empty() { pool = vec!["butterfly"]; }
        let b = pool[(rand() * pool.len() as f64) as usize % pool.len()].to_string();
        sd(|s| { s.buddy = b; s.buddy_cycle = cycle; });
    }
    set_text(&by_id("buddy-lbl"), if phase == "long" { "Long break" } else { "Short break" });
    set_text(&by_id("buddy-time"), txt);
    set_text(&by_id("buddy-tip"), TIPS[(cycle as usize) % TIPS.len()]);
    if reduce_motion() { draw_buddy(&SIDE.get(), 0.0); }
}
fn draw_buddy(sx: &Side, t: f64) {
    let (c, w, h) = fit("buddy-cv");
    let key = if sx.buddy.is_empty() { "butterfly".to_string() } else { sx.buddy.clone() };
    let (sw, sh) = SPRITES.with(|m| m.get(&key).map(|s| (s.w, s.h)).unwrap_or((1.0, 1.0)));
    let s = (w * 0.9 / sw).min(h * 0.8 / sh).floor().max(2.0);
    draw_sprite(&c, &key, w / 2.0, h / 2.0 + (t / 500.0).sin() * 3.0, s, (t / step(&sx.buddy)).floor(), 1.0, false);
}

/* ---------- Up next ---------- */
/// Neglected subject: the one you have gone longest without studying or revising (needs at least one past session or revised topic).
fn neglected(s: &State) -> Option<(Subject, f64)> {
    let mut best: Option<(Subject, f64)> = None;
    for x in &s.subjects {
        let mut last = String::new();
        for se in &s.sessions { if se.subject_id == x.id { let k = study::session_day(se); if k > last { last = k; } } }
        for m in &s.modules { if m.subject == x.name { for t in &m.topics { if let Some(r) = &t.revised { if !r.is_empty() && *r > last { last = r.clone(); } } } } }
        if last.is_empty() { continue; }
        let d = days_since(&last);
        if d >= 5.0 && best.as_ref().map(|b| d > b.1).unwrap_or(true) { best = Some((x.clone(), d)); }
    }
    best
}
fn study_subject(id: String) { sm(|s| s.ui.set("subjectId", &id)); persist(); shell::set_view("study"); study::render_timer(); }
/// Up next: what is on the timetable now, a neglected subject, open school tasks, personal chores, then topics due for revision.
pub fn render_up_next() {
    let bx = by_id("upnext");
    clear(&bx);
    let s = st();
    let tasks: Vec<&Task> = s.tasks.iter().filter(|t| !t.done).take(3).collect();
    let chores: Vec<&Task> = s.chores.iter().filter(|t| !t.done).take(2).collect();
    let mut due: Vec<&Topic> = topics::my_mods(&s).iter().flat_map(|m| m.topics.iter()).filter(|t| topics::is_due(&s, t)).collect();
    due.sort_by(|a, b| if a.revised.as_deref().unwrap_or("") < b.revised.as_deref().unwrap_or("") { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater });
    let row = |lead: web_sys::Element, txt: &str, kind: &str, cls: &str, tip: &str, go: Box<dyn Fn()>| {
        let _ = bx.append_child(&el("button").a("type", "button").c("row nx").a("title", tip).k(&lead).k(&el("span").c("grow").t(txt)).k(&el("span").c(cls).t(kind)).on("click", move |_| go()));
    };
    let nx = plan::tt_next(&s);
    if let Some((p, live)) = &nx {
        let nsj = s.subject(&p.subject_id).cloned();
        let txt = format!("{}{}", plan::slot_name(&s, p), if nsj.is_some() && !p.text.is_empty() { format!(": {}", p.text) } else { String::new() });
        let tip = format!("On your timetable: {} to {}. Click to pick it for your next session.", hhmm(p.st()), hhmm(p.end()));
        let id = nsj.as_ref().map(|x| x.id.clone());
        row(el("i").c("sdot").s(&format!("--c:{}", subject_colour(nsj.as_ref()))), &txt, &if *live { "Now".into() } else { hhmm(p.st()) }, "kind", &tip,
            Box::new(move || match &id { Some(id) => study_subject(id.clone()), None => shell::set_view("plan") }));
    }
    let idle = neglected(&s);
    if let Some((x, d)) = &idle {
        let id = x.id.clone();
        row(el("i").c("sdot").s(&format!("--c:{}", subject_colour(Some(x)))), &x.name, &format!("{}d idle", ns(*d)), "kind idle",
            &format!("{}: {} days since you studied or revised it. Click to pick it for your next session.", x.name, ns(*d)), Box::new(move || study_subject(id.clone())));
    }
    for t in &tasks {
        let sj = if t.subject_id.is_empty() { None } else { s.subject(&t.subject_id) };
        row(el("i").c("sdot").s(&format!("--c:{}", subject_colour(sj))), &t.text, "Task", "kind", "", Box::new(|| { sm(|s| s.ui.set("taskList", "school")); shell::set_view("tasks"); }));
    }
    for t in &chores {
        row(el("i").c("sdot").s("--c:var(--text-3)"), &t.text, "Home", "kind", "", Box::new(|| { sm(|s| s.ui.set("taskList", "personal")); shell::set_view("tasks"); }));
    }
    for t in due.iter().take(3) {
        row(el("span").c("kcode").t(&t.code), &t.title, "Due", "kind due", "", Box::new(|| { sm(|s| s.ui.set("topicFilter", "attention")); shell::set_view("topics"); }));
    }
    if nx.is_none() && idle.is_none() && tasks.is_empty() && chores.is_empty() && due.is_empty() { let _ = bx.append_child(&el("p").c("empty").t("Nothing waiting. Add a task or rate a topic.")); }
    let nxs = by_id("nx-start");
    set_disabled(&nxs, s.timer.running);
    set_text(&nxs, if s.timer.running { "Timer running" } else { "Start focusing" });
}

/// A row of 20 square tiles, filled left to right.
fn pix_bar(bx: &web_sys::Element, frac: f64) {
    if bx.children().length() != 20 { clear(bx); for _ in 0..20 { let _ = bx.append_child(&el("i")); } }
    let lit = jround(frac.max(0.0).min(1.0) * 20.0) as usize;
    for (j, k) in kids(bx).iter().enumerate() { k.set_class_name(if j < lit { "on" } else { "" }); }
}
/// Daily goal: today's saved study time against the target. It resets every day; nothing is kept about missed days.
fn render_goal() {
    let today = today_key();
    let (sec, goal) = { let s = st(); (s.sessions.iter().filter(|x| study::session_day(x) == today).map(|x| x.seconds).sum::<f64>(), s.n("goalMinutes") * 60.0) };
    let frac = if goal != 0.0 { (sec / goal).min(1.0) } else { 1.0 };
    let d = fmt_dur(sec);
    set_text(&by_id("goal-num"), if d.is_empty() { "0m" } else { &d });
    set_text(&by_id("goal-of"), &format!("of {}{}", fmt_dur(goal), if frac >= 1.0 { " · reached" } else { "" }));
    by_id("goal-bar").set_class_name(if frac >= 1.0 { "pix done" } else { "pix" });
    pix_bar(&by_id("goal-bar"), frac);
    sd(|s| s.goal_frac = frac);
    render_day_line();
}
/// Today's sessions on a 7am to 11pm timeline (the Minimal look shows it).
fn render_day_line() {
    let bx = match opt_id("day-line") {
        Some(b) => b,
        None => {
            let b = el("div").a("id", "day-line").c("dayline").a("role", "img");
            let _ = by_id("goal-bar").after_with_node_1(&b);
            let _ = b.after_with_node_1(&el("div").c("daylabels").a("aria-hidden", "true").k(&el("span").t("7am")).k(&el("span").t("3pm")).k(&el("span").t("11pm")));
            b
        }
    };
    clear(&bx);
    let today = today_key();
    let (start, span) = (7.0, 16.0);
    let mut n = 0;
    let s = st();
    for x in &s.sessions {
        if study::session_day(x) != today { continue; }
        let end = js_sys::Date::new(&x.at.as_str().into());
        let stt = js_sys::Date::new(&(end.get_time() - x.seconds * 1000.0).into());
        let h = stt.get_hours() as f64 + stt.get_minutes() as f64 / 60.0;
        let sj = s.subject(&x.subject_id);
        let l = ((h - start) / span * 100.0).max(0.0).min(100.0);
        let w = (x.seconds / 3600.0 / span * 100.0).max(0.8);
        n += 1;
        let _ = bx.append_child(&el("b").s(&format!("left:{}%;width:{}%;background:var(--subj-{})", ns(l), ns(w), ns(sj.map(|v| v.c).unwrap_or(0.0) % 6.0 + 1.0)))
            .a("title", &format!("{} · {}", sj.map(|v| v.name.as_str()).unwrap_or("Session"), fmt_dur(x.seconds))));
    }
    let nw = now();
    let nh = nw.get_hours() as f64 + nw.get_minutes() as f64 / 60.0;
    if nh >= start && nh <= start + span { let _ = bx.append_child(&el("i").c("nowmark").s(&format!("left:{}%", ns((nh - start) / span * 100.0)))); }
    let _ = bx.set_attribute("aria-label", &format!("{}{} today, shown on a timeline from 7am to 11pm", n, if n == 1 { " session" } else { " sessions" }));
}
/// "Now studying": shown on every page except Study while a session is in progress.
pub fn render_now(txt: &str, frac: f64) {
    render_buddy(txt);
    let bx = by_id("now");
    let show = study::has_progress() && st().u("view") != "study" && !on_break();
    hide(&bx, !show);
    if !show { return; }
    let (name, brk) = { let s = st(); (s.subject(s.u("subjectId")).map(|x| x.name.clone()).unwrap_or_else(|| "No subject".into()), s.timer.mode == "pomodoro" && s.timer.phase != "focus") };
    set_text(&by_id("now-sub"), &format!("{} · {}", name, text_of(&by_id("phase"))));
    set_text(&by_id("now-time"), txt);
    pix_bar(&by_id("now-bar"), frac);
    toggle_class(&bx, "brk", brk);
}

/// Topic garden: one flower per science. Height = average confidence; lit petals = share of topics rated Confident or better.
const GARDEN: [(&str, &str); 3] = [("Biology", "#2ED6A0"), ("Chemistry", "#FFC24A"), ("Physics", "#79A9FF")];
fn garden_stats() -> Vec<Bloom> {
    let s = st();
    GARDEN.iter().map(|(name, col)| {
        let (mut n, mut sum, mut conf) = (0, 0, 0);
        if topics::picked(&s, name) { for m in s.modules.iter().filter(|m| m.subject == *name) { for t in &m.topics { n += 1; sum += t.level; if t.level >= 3 { conf += 1; } } } }
        Bloom { name, col, n, avg: if n > 0 { sum as f64 / n as f64 } else { 0.0 }, conf }
    }).collect()
}
fn draw_garden(sx: &mut Side, t: f64) {
    let (c, w, h) = fit("garden");
    let tt = 3.0;
    sx.garden = garden_stats();
    let (col_w, base) = (w / 3.0, h - 8.0);
    let mut x = 0.0;
    while x < w { fr(&c, if (x / tt) as i64 % 2 != 0 { "#5E3B28" } else { "#4A2F20" }, x, base, tt, 8.0); x += tt; }
    for (i, s) in sx.garden.iter().enumerate() {
        let cx = r(col_w * (i as f64 + 0.5));
        let hh = r(3.0 + s.avg / 4.0 * 17.0) as i64;
        let sway = (t / 1100.0 + i as f64 * 1.7).sin();
        for j in 0..hh {
            let jf = j as f64;
            let sxp = cx + r(sway * (jf / hh as f64) * 2.5) * tt;
            fr(&c, if j % 2 != 0 { "#2F9E6B" } else { "#237A52" }, sxp, base - (jf + 1.0) * tt, tt, tt);
            if j > 1 && j % 4 == 2 { fr(&c, "#3FBF86", sxp + tt * if j % 8 == 2 { 1.0 } else { -2.0 }, base - (jf + 1.0) * tt, tt * 2.0, tt); }
        }
        let (hx, hy) = (cx + r(sway * 2.5) * tt, base - (hh as f64 + 1.0) * tt);
        let lit = if s.n > 0 { r(8.0 * s.conf as f64 / s.n as f64) as usize } else { 0 };
        for (k, p) in [[0.0, -2.0], [1.0, -1.0], [2.0, 0.0], [1.0, 1.0], [0.0, 2.0], [-1.0, 1.0], [-2.0, 0.0], [-1.0, -1.0]].iter().enumerate() {
            fr(&c, if k < lit { s.col } else { "rgba(128, 140, 175, 0.28)" }, hx + p[0] * tt, hy + p[1] * tt, tt, tt);
            if k < lit { c.fill_rect(hx + p[0] * tt * 1.5, hy + p[1] * tt * 1.5, tt, tt); }
        }
        fr(&c, "#FFE9A8", hx, hy, tt, tt);
    }
}

/* ---------- the moon blob (left sidebar) ---------- */
// Same clock-driven sky as the bonsai. Asleep at night; by day it blinks and hops with squash and stretch. A dot circles it.
// While a focus session runs it walks to a spot and uses a prop that matches the subject (scroll for History, microscope for Biology, and so on).
fn ease(u: f64) -> f64 { let u = u.max(0.0).min(1.0); u * u * (3.0 - 2.0 * u) }
fn hex_rgb(s: &str) -> [f64; 3] {
    let b = s.as_bytes();
    if b.len() == 7 && b[0] == b'#' && s[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).unwrap() as f64;
        return [p(1), p(3), p(5)];
    }
    let nums: Vec<f64> = s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).take(3).filter_map(|x| x.parse().ok()).collect();
    if nums.len() == 3 { [nums[0], nums[1], nums[2]] } else { [110.0, 155.0, 255.0] }
}
/// A rounded dome, lit from the top left, shaded in 5 steps with a little noise (same look as the bonsai).
fn blob_shape(sx: &mut Side, tw: i32, th: i32, flip: bool) -> std::rc::Rc<Shape> {
    let key = format!("{}x{}{}", tw, th, if flip { "f" } else { "" });
    if let Some(s) = sx.shapes.get(&key) { return s.clone(); }
    let (twf, thf) = (tw as f64, th as f64);
    let inside = |x: i32, y: i32| { let u = (x as f64 + 0.5) / twf * 2.0 - 1.0; let v = (y as f64 + 0.5) / thf * 2.0 - 1.0; u.abs().powf(2.3) + v.abs().powf(if v > 0.0 { 3.0 } else { 2.0 }) <= 1.0 };
    let noise = |x: i32, y: i32| { let n = ((x as f64) * 12.9898 + (y as f64) * 78.233).sin() * 43758.5453; n - n.floor() };
    let craters = [[-0.38, -0.25, 0.2], [0.32, 0.18, 0.15], [-0.08, 0.5, 0.11]];
    let mut g = vec![];
    for y in 0..th {
        let mut row = vec![];
        for x in 0..tw {
            if !inside(x, y) { row.push(-1); continue; }
            let u = (x as f64 + 0.5) / twf * 2.0 - 1.0;
            let v = (y as f64 + 0.5) / thf * 2.0 - 1.0;
            let fu = if flip { -u } else { u };
            let rim = if !(inside(x + 1, y) && inside(x, y + 1)) { -0.3 } else { 0.0 };
            let mut lv = jround((0.6 - 0.3 * fu - 0.38 * v + rim + (noise(x, y) - 0.5) * 0.3) * 4.0) as i32;
            for k in craters { let (dx, dy) = (fu - k[0], v - k[1]); if dx * dx + dy * dy < k[2] * k[2] { lv -= 1; } }
            if fu < -0.3 && v < -0.45 && !(inside(x - 1, y) && inside(x, y - 1)) { lv = 4; }
            row.push(lv.max(0).min(4));
        }
        g.push(row);
    }
    let sh = std::rc::Rc::new(Shape { g, tw, th, ex: [jround(twf * 0.3) as i32, jround(twf * 0.7) as i32 - 1], ey: jround(thf * 0.42) as i32 });
    sx.shapes.insert(key, sh.clone());
    sh
}
/// Outfits unlock with total study hours; ?outfit=100 previews.
fn total_hrs(sx: &mut Side, t: f64) -> f64 {
    if sx.blob.hc == 0.0 || t - sx.blob.hc > 2000.0 { sx.blob.hrs = query_num(&search(), "outfit", false).unwrap_or_else(total_hours); sx.blob.hc = t; }
    sx.blob.hrs
}
/// Hat: sprout 5h, cap 20h, crown 100h; scarf 50h.
fn draw_outfit(c: &Ctx, hrs: f64, cx: f64, py: f64, bt: f64, dir: f64, tw: f64, th: f64, t: f64) {
    let o = |x: f64, y: f64, w: f64, h: f64, col: &str| fr(c, col, r(cx + (if dir > 0.0 { x } else { -x - w }) * bt), r(py + y * bt), r(w * bt), r(h * bt));
    let sway = r((t / 600.0).sin());
    if hrs >= 50.0 { let (sy, sw) = (r(th * 0.6), tw - 5.0); o(-sw / 2.0, sy, sw, 2.0, "#E8A33D"); o(-sw / 2.0, sy + 1.0, sw, 1.0, "#C9822B"); o(sw / 2.0 - 3.0, sy + 2.0, 2.0, 2.0, "#E8A33D"); o(sw / 2.0 - 3.0, sy + 3.0, 2.0, if sway > 0.0 { 2.0 } else { 1.0 }, "#C9822B"); }
    if hrs >= 100.0 { o(-3.0, -2.0, 6.0, 2.0, "#F2C14E"); o(-3.0, -3.0, 1.0, 1.0, "#F2C14E"); o(-0.5, -3.0, 1.0, 1.0, "#F2C14E"); o(2.0, -3.0, 1.0, 1.0, "#F2C14E"); o(-3.0, -1.0, 6.0, 1.0, "#D9A02E"); o(-0.5, -1.5, 1.0, 1.0, "#E0524F"); }
    else if hrs >= 20.0 { o(-2.0, -1.0, 4.0, 1.0, "#E0524F"); o(-4.0, 0.0, 8.0, 2.0, "#E0524F"); o(-4.0, 1.0, 8.0, 1.0, "#B83B38"); o(3.0, 1.0, 3.0, 1.0, "#B83B38"); }
    else if hrs >= 5.0 { o(-0.5, -2.0, 1.0, 2.0, "#3F7A2E"); o(-2.5 + sway * 0.5, -3.0, 2.0, 1.0, "#6FAE45"); o(0.5 - sway * 0.5, -3.5, 2.0, 1.0, "#8CCB5E"); }
}
/// Which prop the blob uses right now: only while a focus session is running.
fn study_prop() -> String {
    if let Some(w) = query_word(&search(), "study") { return w; }   // ?study=history previews a prop
    if !study::running() || !study::is_focus() { return String::new(); }
    let n = { let s = st(); s.subject(s.u("subjectId")).map(|x| x.name.to_lowercase()).unwrap_or_default() };
    let has = |p: &str| n.contains(p);
    if has("histor") { "history" } else if has("biolog") { "biology" } else if has("chem") { "chemistry" } else if has("phys") { "physics" } else if has("math") { "maths" }
    else if ["italian", "french", "german", "spanish", "language"].iter().any(|p| has(p)) && !has("english") { "languages" }
    else if has("english") || has("literature") { "english" } else if has("comput") { "computing" } else if has("design") || has("tech") { "dt" } else { "english" }.into()
}
fn draw_prop(c: &Ctx, key: &str, ox: f64, ground: f64, s: f64, t: f64) {   // ox = centre x of the prop, ground = y of the floor
    let px = |x: f64, y: f64, col: &str, w: f64, hh: f64| fr(c, col, r(ox + x * s), r(y), r(w * s), r(hh * s));
    let grid = |rows: &[&str], map: &[(char, &str)], x0: f64, y0: f64| {
        for (y, row) in rows.iter().enumerate() { for (x, ch) in row.chars().enumerate() { if let Some(m) = map.iter().find(|m| m.0 == ch) { px(x0 + x as f64, y0 + y as f64 * s, m.1, 1.0, 1.0); } } }
    };
    let bob = (t / 500.0).sin() * 2.0;
    let pi = std::f64::consts::PI;
    match key {
        "history" => {   // a scroll that rolls open and shut
            let l = 3.0 + r(3.0 * (0.5 + 0.5 * (t / 1500.0).sin()));
            let yb = ground - 3.0 * s + bob;
            let yt = yb - (l + 1.0) * s;
            px(-3.5, yt, "#C9964A", 7.0, 1.0); px(-3.5, yt, "#8A5A2B", 1.0, 1.0); px(2.5, yt, "#8A5A2B", 1.0, 1.0); px(-3.5, yb, "#C9964A", 7.0, 1.0); px(-3.5, yb, "#8A5A2B", 1.0, 1.0); px(2.5, yb, "#8A5A2B", 1.0, 1.0);
            px(-2.5, yt + s, "#F2E2B8", 5.0, l);
            let mut k = 0.0;
            while k < l { px(-2.0, yt + (k + 1.4) * s, "#9A7B4F", 2.0 + ((k as i64 * 7) % 3) as f64, 0.35); k += 2.0; }
        }
        "biology" => {   // a microscope, with the cells it sees in a bubble
            grid(&["..ggg....", "..gdg....", "..ddd....", "..gdg..d.", "..ddd.dd.", "..gdgdd..", ".lllll...", "..ddd....", "ddddddddd"], &[('g', "#C8CEDC"), ('d', "#7C869E"), ('l', "#79B8FF")], -4.5, ground - 9.0 * s);
            let (cx, cy) = (ox + 1.0 * s, ground - 15.0 * s + bob);
            for dy in -4i32..=4 { for dx in -4i32..=4 { let d = ((dx * dx + dy * dy) as f64).sqrt(); if d <= 4.2 { fr(c, if d > 3.3 { "#CFE8FF" } else { "rgba(8,26,44,0.7)" }, r(cx + dx as f64 * 4.0), r(cy + dy as f64 * 4.0), 4.0, 4.0); } } }
            for i in 0..3 { let fi = i as f64; let (qx, qy) = (cx + (t / 520.0 + fi * 2.1).cos() * 9.0, cy + (t / 430.0 + fi * 3.3).sin() * 8.0); fr(c, "#7CFFB2", r(qx - 3.0), r(qy - 3.0), 6.0, 6.0); fr(c, "#1F8F5E", r(qx - 1.0), r(qy - 1.0), 2.0, 2.0); }
            fr(c, "#CFE8FF", r(ox + 0.5 * s), r(ground - 10.5 * s), 3.0, 3.0); c.fill_rect(r(ox + 0.9 * s), r(ground - 12.0 * s), 4.0, 4.0);
        }
        "chemistry" => {   // a flask with colour-changing liquid and bubbles
            let liq = format!("hsl({},80%,62%)", ns(r(200.0 + 90.0 * (t / 2200.0).sin())));
            grid(&["..g.g..", "..g.g..", "..g.g..", ".g...g.", "g.....g", "g.....g", "ggggggg"], &[('g', "#6F8CB3")], -3.5, ground - 7.0 * s);
            px(-1.5, ground - 3.0 * s, &liq, 3.0, 1.0); px(-2.5, ground - 2.0 * s, &liq, 5.0, 1.0); px(-2.5, ground - 2.0 * s, &liq, 5.0, 1.0);
            for i in 0..4 { let fi = i as f64; let u = ((t / 1600.0) + fi / 4.0) % 1.0; c.set_global_alpha(1.0 - u); fr(c, &liq, r(ox + (-1.0 + fi * 0.7) * s + (u * 8.0 + fi).sin() * 3.0), r(ground - 4.0 * s - u * 4.0 * s), 3.0, 3.0); }
            c.set_global_alpha(1.0);
        }
        "physics" => {   // an atom
            let ay = ground - 8.0 * s + bob;
            for i in 0..3 {
                let an = i as f64 * pi / 3.0;
                let (ca, sa) = (an.cos(), an.sin());
                for k in 0..20 { let p = k as f64 / 20.0 * 6.283; let (ex, ey) = (p.cos() * 3.6 * s, p.sin() * 1.3 * s); fr(c, "rgba(63,182,240,0.45)", r(ox + ex * ca - ey * sa), r(ay + ex * sa + ey * ca), 2.0, 2.0); }
                let q = t / 600.0 + i as f64 * 2.1;
                let (exx, eyy) = (q.cos() * 3.6 * s, q.sin() * 1.3 * s);
                fr(c, "#3FB6F0", r(ox + exx * ca - eyy * sa - 2.0), r(ay + exx * sa + eyy * ca - 2.0), 5.0, 5.0);
            }
            fr(c, "#FF8A5C", r(ox - s * 0.8), r(ay - s * 0.8), r(s * 1.6), r(s * 1.6)); fr(c, "#FFD27A", r(ox - s * 0.4), r(ay - s * 0.5), r(s * 0.6), r(s * 0.6));
        }
        "maths" => {   // a calculator with flickering digits
            px(-3.5, ground - 8.0 * s, "#3A4256", 7.0, 8.0); px(-2.5, ground - 7.0 * s, "#9CE8B4", 5.0, 2.0);
            for i in 0..4 { let fi = i as f64; if ((t / 280.0).floor() * 7.3 + fi * 4.1).sin() > -0.2 { px(-2.2 + fi * 1.2, ground - 6.6 * s, "#1F4A30", 0.8, 1.2); } }
            let press = ((t / 450.0).floor() as i64).rem_euclid(6);
            for i in 0..6 { px(-2.5 + (i % 3) as f64 * 2.0, ground - (4.0 - (i / 3) as f64 * 2.0) * s, if i == press { "#FFD27A" } else { "#8A93A8" }, 1.0, 1.0); }
        }
        "languages" => {   // a speech bubble that is "talking"
            let by = ground - 10.0 * s + bob;
            px(-4.5, by, "#F4F0E6", 9.0, 5.0); px(-3.5, by, "#F4F0E6", 1.0, 1.0); px(-3.5, by + 5.0 * s, "#F4F0E6", 1.0, 1.0); px(-4.5, by + 6.0 * s, "#F4F0E6", 1.0, 1.0);
            for i in 0..3 { let fi = i as f64; let on_ = (t / 260.0 - fi * 0.9).sin() > 0.0; px(-2.0 + fi * 1.6, by + if on_ { 1.8 } else { 2.3 } * s, if on_ { "#3A4256" } else { "#8A93A8" }, 1.0, 1.0); }
        }
        "computing" => {   // a laptop with typing lines
            px(-4.5, ground - 6.0 * s, "#2A3142", 9.0, 5.0); px(-3.5, ground - 5.0 * s, "#0E1A2B", 7.0, 3.0); px(-5.5, ground - s, "#8A93A8", 11.0, 1.0);
            let f = (t / 220.0).floor() as i64;
            for i in 0..3 { px(-3.0, ground - (4.4 - i as f64) * s, "#7CFFB2", 1.0 + ((f + i * 3).rem_euclid(5)) as f64, 0.5); }
            if ((t / 400.0).floor() as i64).rem_euclid(2) == 1 { px(-3.0 + 1.0 + ((f + 6).rem_euclid(5)) as f64, ground - 2.4 * s, "#FFFFFF", 0.5, 0.7); }
        }
        "dt" => {   // a turning gear
            let (gy, rot) = (ground - 5.0 * s + bob, t / 900.0);
            for k in 0..8 { let ga = rot + k as f64 * pi / 4.0; fr(c, "#B8C0D6", r(ox + ga.cos() * 3.5 * s - s * 0.6), r(gy + ga.sin() * 3.5 * s - s * 0.6), r(s * 1.2), r(s * 1.2)); }
            for yy in -3i32..=3 { for xx in -3i32..=3 { let dd = ((xx * xx + yy * yy) as f64).sqrt(); if dd <= 3.0 && dd > 1.2 { fr(c, "#B8C0D6", r(ox + xx as f64 * s - s / 2.0), r(gy + yy as f64 * s - s / 2.0), s, s); } } }
        }
        _ => {   // english and everything else: an open book with turning pages
            grid(&[".........", "wwwww.wwwww", "wwwww.wwwww", "wwwww.wwwww", "bbbbbbbbbbb"], &[('w', "#F4F0E6"), ('b', "#7A4A2B")], -5.5, ground - 5.0 * s);
            for i in 0..2 { for k in 0..2 { px(-4.5 + i as f64 * 6.0, ground - (3.7 - k as f64 * 1.2) * s, "#9AA3B5", 3.0 - k as f64, 0.35); } }
            let f = (t % 2800.0) / 2800.0;
            if f < 0.4 { let col = r(5.0 - 10.0 * (f / 0.4)); px(col, ground - 5.6 * s, "#FFFFFF", 1.0, 3.8); }
        }
    }
}
fn draw_blob(t: f64) {
    let mut sx = SIDE.get_mut();
    let sx = &mut *sx;
    let (c, w, h) = fit("blob");
    let (hr, prop) = (hour_now(), study_prop());
    let night = hr < 6.5 || hr >= 20.0;
    let asleep = night && prop.is_empty();
    let s2 = (h / 20.0).floor().min(7.0).max(4.0);
    let (bt, ground) = (4.0, h - 22.0);
    let acc = hex_rgb(&{ let a = colour(sx, "accent"); if a.is_empty() { "#6E9BFF".to_string() } else { a } });
    let (margin, spot) = (7.0 * s2, w * 0.34);
    let pal = [rgb(mix(acc, [0.0; 3], 0.5)), rgb(mix(acc, [0.0; 3], 0.27)), rgb(acc), rgb(mix(acc, [255.0; 3], 0.3)), rgb(mix(acc, [255.0; 3], 0.62))];
    draw_sky(&c, w, h, 4.0, t);
    fr(&c, "#2B1D16", 0.0, ground, w, h);
    fr(&c, &colour(sx, "line"), 0.0, ground, w, 1.0);
    let mut gx = 0.0;
    while gx < w { let gi = gx as i64; fr(&c, "#3B5E2A", gx + ((gi * 7) % 5) as f64, ground - 2.0, 2.0, 2.0); c.fill_rect(gx + 1.0 + ((gi * 5) % 4) as f64, ground - 3.0, 1.0, 1.0); gx += 9.0; }   // grass tufts
    let b = &mut sx.blob;
    if b.x.map(|x| x > w - margin || x < margin).unwrap_or(true) { b.x = Some(if prop.is_empty() { w / 2.0 } else { spot }); b.mode = "idle"; b.until = t + 1200.0; }
    let mut bx = b.x.unwrap();
    let (mut lift, mut sxk, mut syk, mut air) = (0.0, 1.0, 1.0, false);
    if asleep { b.mode = "idle"; b.until = t + 1500.0; let br = (t / 1300.0).sin(); syk = 1.0 + br * 0.05; sxk = 1.0 - br * 0.03; }   // asleep: slow breathing
    else if b.mode == "idle" {
        let bob = (t / if prop.is_empty() { 420.0 } else { 700.0 }).sin();
        syk = 1.0 + bob * 0.04; sxk = 1.0 - bob * 0.03;
        if !prop.is_empty() {
            if (bx - spot).abs() > 4.0 && t >= b.until { b.from = bx; b.tx = spot; b.dir = if spot > bx { 1.0 } else { -1.0 }; b.t0 = t; b.mode = "hop"; }   // walk to the study spot
            else if (bx - spot).abs() <= 4.0 { b.dir = 1.0; if b.arrive == 0.0 { b.arrive = t; } }
        } else {
            b.arrive = 0.0;
            if t >= b.until {   // plan the next hop
                let mut tx = (bx + (rand() - 0.5) * w * 0.8).min(w - margin).max(margin);
                if (tx - bx).abs() < 24.0 { tx = (bx + if bx > w / 2.0 { -1.0 } else { 1.0 } * 40.0).min(w - margin).max(margin); }
                b.from = bx; b.tx = tx; b.dir = if tx > bx { 1.0 } else { -1.0 }; b.t0 = t; b.mode = "hop";
            }
        }
    }
    if b.mode == "hop" && !asleep {
        let u = (t - b.t0) / 780.0;
        if u >= 1.0 { bx = b.tx; b.mode = "idle"; b.until = t + 1000.0 + rand() * 2200.0; }
        else if u < 0.2 { let d = ease(u / 0.2); syk = 1.0 - 0.2 * d; sxk = 1.0 + 0.14 * d; }   // crouch
        else if u < 0.82 { let j = (u - 0.2) / 0.62; air = true; let sj = (j * std::f64::consts::PI).sin(); lift = sj * h * 0.2; syk = 1.0 + 0.14 * sj; sxk = 1.0 - 0.1 * sj; bx = b.from + (b.tx - b.from) * ease(j); }
        else { let l = 1.0 - ease((u - 0.82) / 0.18); syk = 1.0 - 0.18 * l; sxk = 1.0 + 0.12 * l; bx = b.tx; }   // land
    }
    b.x = Some(bx);
    let (bdir, barrive, bmode) = (b.dir, b.arrive, b.mode);
    let studying = !prop.is_empty() && bmode == "idle" && (bx - spot).abs() <= 4.0;
    if studying {   // a little nod while it studies
        let nod = (t / 900.0).sin().max(0.0);
        syk *= 1.0 - 0.05 * nod; sxk *= 1.0 + 0.03 * nod;
        c.set_global_alpha(ease((t - barrive) / 500.0)); draw_prop(&c, &prop, spot + 7.5 * s2, ground, s2, t); c.set_global_alpha(1.0);
    }
    let tw = (16.0 * sxk).round().max(10.0) as i32;
    let th = (15.0 * syk).round().max(9.0) as i32;
    let sp = blob_shape(sx, tw, th, bdir < 0.0);
    let px = r(bx - tw as f64 * bt / 2.0);
    let py = r(ground - lift - th as f64 * bt);
    let shw = (1.0 - lift / (h * 0.35)).max(0.4);
    fr(&c, "rgba(0,0,0,0.28)", r(bx - 7.0 * bt * shw), ground - 2.0, r(14.0 * bt * shw), 3.0);
    for y in 0..sp.th { for x in 0..sp.tw { let lv = sp.g[y as usize][x as usize]; if lv < 0 { continue; } fr(&c, &pal[lv as usize], px + x as f64 * bt, py + y as f64 * bt, bt, bt); } }
    let cyc = (t % 3400.0) / 3400.0;   // eyes: closed asleep, quick blink, look at the prop
    let shut = asleep || cyc < 0.045;
    let look = if asleep { 0.0 } else if studying { 1.0 } else { bdir * if air { 1.0 } else { 0.0 } };
    let ey2 = py + sp.ey as f64 * bt;
    c.set_fill_style_str("#0B1020");
    for ex in sp.ex { let ex2 = px + (ex as f64 + look) * bt; if shut { c.fill_rect(ex2 - 2.0, ey2 + bt, bt + 4.0, 2.0); } else { c.fill_rect(ex2, ey2, bt, bt * 2.0); } }
    if !asleep { c.set_fill_style_str("rgba(255,140,170,0.6)"); c.fill_rect(px + (sp.ex[0] as f64 - 2.0 + look) * bt, ey2 + bt * 2.0, bt * 2.0, bt); c.fill_rect(px + (sp.ex[1] as f64 + 1.0 + look) * bt, ey2 + bt * 2.0, bt * 2.0, bt); }   // cheeks
    let hrs = total_hrs(sx, t);
    draw_outfit(&c, hrs, px + tw as f64 * bt / 2.0, py, bt, bdir, tw as f64, th as f64, t);
    let (a, mx, my) = (t / 1500.0, bx, py + th as f64 * bt * 0.42);
    for k in (0..=3).rev() {   // the orbiting dot, with a short fading trail
        let ak = a - k as f64 * 0.18;
        let (ox, oy, back) = (mx + ak.cos() * 6.5 * s2, my + ak.sin() * 2.5 * s2, ak.sin() < 0.0);
        let sz = if back { 3.0 } else { 4.0 } - if k > 1 { 1.0 } else { 0.0 };
        c.set_global_alpha(if back { 0.45 } else { 1.0 } * (1.0 - k as f64 * 0.22));
        fr(&c, &pal[4], r(ox - sz / 2.0), r(oy - sz / 2.0), sz, sz);
    }
    c.set_global_alpha(1.0);
    if asleep {   // floating z's
        for z in 0..3 {
            let q = ((t / 3200.0) + z as f64 / 3.0) % 1.0;
            c.set_global_alpha((q * std::f64::consts::PI).sin() * 0.9);
            let zs = 3.0 + z as f64 * 1.5;
            fr(&c, "#FFF4DC", r(bx + 3.0 * s2 + q * 16.0 + (q * 9.0).sin() * 2.0), r(py - 4.0 - q * 34.0), zs, zs);
        }
    }
    c.set_global_alpha(1.0);
}

fn is_min() -> bool { shell::is_min() }
pub fn draw_side(t: f64, mv: bool) {
    if is_min() { return; }
    let mut sx = SIDE.get_mut();
    draw_tank(&mut sx, t, mv);
    draw_tree(&mut sx, t, mv);
    draw_garden(&mut sx, t);
    draw_zoo(&sx, t);
    if !is_hidden(&by_id("buddy")) { draw_buddy(&sx, t); }
}
thread_local! {
    static SIDE_FRAME: js_sys::Function = func(|t| { SIDE_FRAME.with(raf); if doc().hidden() || hel("side").offset_parent().is_none() { return; } draw_side(t, true); });
    static BLOB_FRAME: js_sys::Function = func(|t| { BLOB_FRAME.with(raf); if doc().hidden() || hel("blob").offset_parent().is_none() { return; } draw_blob(t); });
}
pub fn start_frames() { SIDE_FRAME.with(raf); BLOB_FRAME.with(raf); }

/* ---------- focus sound: rain and fire are real recordings (sounds/, CC0 from OpenGameArt); white and brown noise are made in the browser ---------- */
const SOUNDS: [(&str, &str); 4] = [("white", "White"), ("rain", "Rain"), ("brown", "Brown"), ("fire", "Fire")];
fn sound_gain(k: &str) -> f32 { match k { "white" => 0.3, "rain" => 0.6, "brown" => 0.55, "fire" => 0.8, _ => 0.0 } }
fn sample_file(k: &str) -> Option<&'static str> { match k { "rain" => Some("sounds/rain.mp3"), "fire" => Some("sounds/fire.ogg"), _ => None } }
struct Snd { kind: String, srcs: Vec<AudioBufferSourceNode>, gain: Option<GainNode>, token: u32, samples: HashMap<String, AudioBuffer> }
static SND: G<Snd> = G::new();
static AUDIO: G<AudioContext> = G::new();
fn audio() -> Option<AudioContext> { AUDIO.cloned() }
pub fn unlock_audio() {
    if audio().is_none() { if let Ok(a) = AudioContext::new() { AUDIO.put(Some(a)); } }
    if let Some(a) = audio() { if a.state() == AudioContextState::Suspended { let _ = a.resume(); } }
}
pub fn beep() {
    let Some(a) = audio() else { return };
    let go = || -> Result<(), JsValue> {
        let t0 = a.current_time();
        for (i, d) in [0.0, 0.28, 0.56].iter().enumerate() {
            let o = a.create_oscillator()?;
            let g = a.create_gain()?;
            o.set_type(web_sys::OscillatorType::Sine);
            o.frequency().set_value([660.0, 784.0, 988.0][i]);
            g.gain().set_value_at_time(0.0001, t0 + d)?;
            g.gain().exponential_ramp_to_value_at_time(0.2, t0 + d + 0.03)?;
            g.gain().exponential_ramp_to_value_at_time(0.0001, t0 + d + 0.3)?;
            o.connect_with_audio_node(&g)?;
            g.connect_with_audio_node(&a.destination())?;
            o.start_with_when(t0 + d)?;
            o.stop_with_when(t0 + d + 0.32)?;
        }
        Ok(())
    };
    let _ = go();
}
fn sound_vol() -> f32 { let v = num_str(st().u("volume")) / 100.0; (if v.is_nan() { 0.0 } else { v }).max(0.0).min(1.0) as f32 }
fn noise_buf(a: &AudioContext, brown: bool) -> Result<AudioBuffer, JsValue> {
    let n = (a.sample_rate() * 4.0) as u32;
    let buf = a.create_buffer(1, n, a.sample_rate())?;
    let mut d = vec![0f32; n as usize];
    let mut last = 0.0f64;
    for x in d.iter_mut() {
        let w = rand() * 2.0 - 1.0;
        if brown { last = (last + 0.02 * w) / 1.02; *x = (last * 3.5) as f32; } else { *x = w as f32; }
    }
    buf.copy_to_channel(&d, 0)?;
    Ok(buf)
}
fn stop_sound() {
    let mut s = SND.get_mut();
    s.token += 1;
    for x in s.srcs.drain(..) { let n: &web_sys::AudioScheduledSourceNode = x.as_ref(); let _ = n.stop(); }
    if let Some(g) = s.gain.take() { let _ = g.disconnect(); }
    s.kind = "off".into();
}
/// Fire plays the short loop twice at different speeds, so the pattern does not repeat obviously.
fn start_sample(kind: &str, buf: &AudioBuffer) -> Result<(), JsValue> {
    let a = audio().ok_or(JsValue::NULL)?;
    let gain = a.create_gain()?;
    gain.gain().set_value(sound_vol() * sound_gain(kind));
    gain.connect_with_audio_node(&a.destination())?;
    let rates: &[f32] = if kind == "fire" { &[1.0, 0.83] } else { &[1.0] };
    let mut srcs = vec![];
    for (i, rate) in rates.iter().enumerate() {
        let src = a.create_buffer_source()?;
        let g = a.create_gain()?;
        src.set_buffer(Some(buf)); src.set_loop(true); src.playback_rate().set_value(*rate); g.gain().set_value(if i > 0 { 0.7 } else { 1.0 });
        src.connect_with_audio_node(&g)?; g.connect_with_audio_node(&gain)?;
        src.start_with_when_and_grain_offset(0.0, rand() * buf.duration())?;
        srcs.push(src);
    }
    let mut s = SND.get_mut();
    s.srcs.extend(srcs);
    s.gain = Some(gain);
    Ok(())
}
/// The built-in fallback for rain and fire, and the real thing for white and brown.
fn start_noise(kind: &str) -> Result<(), JsValue> {
    let a = audio().ok_or(JsValue::NULL)?;
    let src = a.create_buffer_source()?;
    let gain = a.create_gain()?;
    src.set_buffer(Some(&noise_buf(&a, kind == "brown" || kind == "fire")?));
    src.set_loop(true);
    let node: web_sys::AudioNode = if kind == "rain" {
        let hp = a.create_biquad_filter()?; hp.set_type(web_sys::BiquadFilterType::Highpass); hp.frequency().set_value(700.0);
        let f = a.create_biquad_filter()?; f.set_type(web_sys::BiquadFilterType::Lowpass); f.frequency().set_value(4500.0);
        src.connect_with_audio_node(&hp)?; hp.connect_with_audio_node(&f)?; f.into()
    } else if kind == "fire" {
        let f = a.create_biquad_filter()?; f.set_type(web_sys::BiquadFilterType::Lowpass); f.frequency().set_value(900.0); src.connect_with_audio_node(&f)?; f.into()
    } else { src.clone().into() };
    node.connect_with_audio_node(&gain)?;
    gain.connect_with_audio_node(&a.destination())?;
    gain.gain().set_value(sound_vol() * match kind { "rain" => 0.5, "fire" => 0.55, k => sound_gain(k) });
    src.start()?;
    let mut s = SND.get_mut();
    s.srcs.push(src);
    s.gain = Some(gain);
    Ok(())
}
fn set_sound(kind: &str) {
    stop_sound();
    if kind != "off" {
        unlock_audio();
        if audio().is_none() { toast("This browser cannot play sound."); }
        else {
            SND.get_mut().kind = kind.into();
            if let Some(file) = sample_file(kind) {
                let mine = SND.get().token;
                let cached = SND.get().samples.get(kind).cloned();
                let k = kind.to_string();
                let k2 = k.clone();
                let play = move |buf: Option<AudioBuffer>| {
                    if mine != SND.get().token { return; }   // the person switched sound while it loaded
                    let ok = match &buf { Some(b) => start_sample(&k, b), None => start_noise(&k) };
                    if ok.is_err() { stop_sound(); render_sound(); toast("This browser could not start the sound."); }
                };
                match cached {
                    Some(b) => play(Some(b)),
                    None => wasm_bindgen_futures::spawn_local(async move {
                        let buf = load_sample(file).await;
                        if let Some(b) = &buf { SND.get_mut().samples.insert(k2, b.clone()); }
                        play(buf);
                    }),
                }
            } else if start_noise(kind).is_err() { stop_sound(); toast("This browser could not start the sound."); }
        }
    }
    render_sound();
}
/// Resolves to the decoded recording, or None when the file cannot be loaded (e.g. opened from a file).
async fn load_sample(file: &str) -> Option<AudioBuffer> {
    use wasm_bindgen_futures::JsFuture;
    let resp: web_sys::Response = JsFuture::from(win().fetch_with_str(file)).await.ok()?.dyn_into().ok()?;
    if !resp.ok() { return None; }
    let ab: js_sys::ArrayBuffer = JsFuture::from(resp.array_buffer().ok()?).await.ok()?.dyn_into().ok()?;
    let a = audio()?;
    JsFuture::from(a.decode_audio_data(&ab).ok()?).await.ok()?.dyn_into().ok()
}
pub fn render_sound() {
    let kind = SND.get().kind.clone();
    for b in kids(&by_id("snd-seg")) { pressed(&b, attr(&b, "data-snd") == kind); }
    inp("snd-vol").set_value(&ns(jround(sound_vol() as f64 * 100.0)));
}

pub fn bind() {
    for (k, label) in SOUNDS {
        let b = el("button").a("type", "button").a("data-snd", k).t(label).on("click", move |_| { let cur = SND.get().kind.clone(); set_sound(if cur == k { "off" } else { k }); });
        let _ = by_id("snd-seg").append_child(&b);
    }
    on_id("snd-vol", "input", |_| {
        let v = inp("snd-vol").value();
        sm(|s| s.ui.set("volume", &v));
        let (g, k) = { let s = SND.get(); (s.gain.clone(), s.kind.clone()) };
        if let Some(g) = g { g.gain().set_value(sound_vol() * sound_gain(&k)); }
    });
    on_id("snd-vol", "change", |_| persist());
    on_id("zoo", "mousemove", |e| {
        let m: web_sys::MouseEvent = e.unchecked_into();
        let rc = by_id("zoo").get_bounding_client_rect();
        let i = ((m.client_x() as f64 - rc.left()) / (rc.width() / 4.0)).floor() + 4.0 * ((m.client_y() as f64 - rc.top()) / (rc.height() / 2.0)).floor();
        let Some(z) = (if i >= 0.0 { ZOO.get(i as usize) } else { None }) else { hide_tip(); return };
        let hrs = total_hours();
        show_tip(&format!("{}{}", sprite_name(z.0), if hrs >= z.1 { " · unlocked".to_string() } else { format!(" · unlocks after {}h of study ({} to go)", ns(z.1), fmt_dur(jround((z.1 - hrs) * 3600.0))) }), m.client_x() as f64, m.client_y() as f64);
    });
    on_id("zoo", "mouseleave", |_| hide_tip());
    on_id("tank", "mousemove", |e| {
        let m: web_sys::MouseEvent = e.unchecked_into();
        let rc = by_id("tank").get_bounding_client_rect();
        let (x, y) = (m.client_x() as f64 - rc.left(), m.client_y() as f64 - rc.top());
        let hit = sd(|s| s.fish.iter().filter(|(_, f)| f.bx.map(|b| x >= b.0 && x <= b.0 + b.2 && y >= b.1 && y <= b.1 + b.3).unwrap_or(false)).last().map(|(_, f)| f.label.clone()));
        match hit { Some(l) => show_tip(&l, m.client_x() as f64, m.client_y() as f64), None => hide_tip() }
    });
    on_id("tank", "mouseleave", |_| hide_tip());
    on_id("garden", "mousemove", |e| {
        let m: web_sys::MouseEvent = e.unchecked_into();
        let rc = by_id("garden").get_bounding_client_rect();
        let i = ((m.client_x() as f64 - rc.left()) / rc.width() * 3.0).floor().max(0.0).min(2.0) as usize;
        let tip = sd(|s| s.garden.get(i).map(|g| format!("{} · average {} of 4 · {} of {} topics confident", g.name, to_fixed(g.avg, 1), g.conf, g.n)));
        if let Some(t) = tip { show_tip(&t, m.client_x() as f64, m.client_y() as f64); }
    });
    on_id("garden", "mouseleave", |_| hide_tip());
    on_id("now", "click", |_| shell::set_view("study"));
    on_id("nx-start", "click", |_| { shell::set_view("study"); if !study::running() { study::start(); } render_up_next(); });
    on(&win(), "resize", |_| if reduce_motion() { draw_side(0.0, false); });
}
