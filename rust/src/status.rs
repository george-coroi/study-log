//! Touches carried over from the old ASCII look, for Minimal only: a live status line along the bottom
//! (what the timer is doing, a session bar, today, a clock) and page titles that type themselves out.
use crate::prelude::*;

struct Status { n: u64, view: String, typing: Option<(web_sys::Element, Vec<char>, usize)> }
static STATUS: G<Status> = G::new();

pub fn start() {
    STATUS.put(Some(Status { n: 0, view: String::new(), typing: None }));
    interval(100, tick);
}

fn tick() {
    let (look, view) = { let s = st(); (s.u("look").to_string(), s.u("view").to_string()) };
    let mut a = STATUS.get_mut();
    if look != "minimal" {
        if let Some((e, full, _)) = a.typing.take() { set_text(&e, &full.iter().collect::<String>()); }
        a.view.clear();
        return;
    }
    a.n += 1;
    let n = a.n;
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
    let (el_, run, w) = (study::elapsed(), study::running(), 24usize);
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
    let l = by_id("sb-left");
    if text_of(&l) != left { set_text(&l, &left); }
    set_text(&by_id("sb-bar"), &format!("[{}] {:>3}%", bar, ns(jround(frac * 100.0))));
    let rt = by_id("sb-right");
    if text_of(&rt) != right { set_text(&rt, &right); }
}
