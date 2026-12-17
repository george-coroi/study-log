// Plan: a weekly revision timetable, a builder that fills your free time, and spaced-repetition suggestions.
use crate::prelude::*;
use std::collections::{HashMap, HashSet};

pub const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const REVIEW_GAP: [f64; 5] = [0.0, 2.0, 4.0, 7.0, 14.0]; // days before a topic of that confidence level is worth revising again
const PPM: f64 = 1.3; // timetable: pixels per minute
const GAP: f64 = 24.0; // the height of a folded run of empty hours
const BLOCKS: [i64; 9] = [20, 25, 30, 40, 45, 50, 60, 75, 90];
const BREAKS: [i64; 6] = [0, 5, 10, 15, 20, 30];

pub fn week_key() -> String { dkey(&monday_of(&now())) }
pub fn today_idx() -> i64 { day_idx(&now()) as i64 }
pub fn now_mins() -> i64 { let d = now(); (d.get_hours() * 60 + d.get_minutes()) as i64 }
pub fn slot_name(s: &State, p: &Slot) -> String { match s.subject(&p.subject_id) { Some(sj) => sj.name.clone(), None => if p.text.is_empty() { "Revision".into() } else { p.text.clone() } } }
fn start_val(sl: &web_sys::HtmlSelectElement) -> Option<i64> { let v = sl.value(); if v.is_empty() { None } else { Some(num_str(&v) as i64) } }
/// Times every `step` minutes. A value off that grid (a built block at 17:55) still gets its own option.
fn fill_times(sl: &web_sys::HtmlSelectElement, from: i64, to: i64, step: i64, val: Option<i64>, any: Option<&str>) {
    let mut ms: Vec<i64> = (0..).map(|i| from + i * step).take_while(|m| *m <= to).collect();
    if let Some(v) = val { if !ms.contains(&v) { ms.push(v); ms.sort(); } }
    clear(sl);
    if let Some(a) = any { let _ = sl.append_child(&opt("", a)); }
    for x in ms { let _ = sl.append_child(&opt(&x.to_string(), &hhmm(x))); }
    sl.set_value(&val.map(|v| v.to_string()).unwrap_or_default());
}
fn fill_nums(sl: &web_sys::HtmlSelectElement, list: &[i64], val: i64) {
    let mut l = list.to_vec();
    if !l.contains(&val) { l.push(val); l.sort(); }
    clear(sl);
    for n in l { let _ = sl.append_child(&opt(&n.to_string(), &if n != 0 { format!("{n} min") } else { "None".into() })); }
    sl.set_value(&val.to_string());
}
fn fill_days(sl: &web_sys::HtmlSelectElement, val: i64) {
    if sl.options().length() == 0 { for (i, n) in DAYS.iter().enumerate() { let _ = sl.append_child(&opt(&i.to_string(), n)); } }
    sl.set_value(&val.to_string());
}
fn fill_plan_subjects(sl: &web_sys::HtmlSelectElement, val: &str) {
    let s = st();
    clear(sl);
    let _ = sl.append_child(&opt("", "Any subject"));
    for x in &s.subjects { let _ = sl.append_child(&opt(&x.id, &subject_label(x))); }
    sl.set_value(if s.subject(val).is_some() { val } else { "" });
}
struct Sug { code: String, title: String, id: String, subject: String, level: i64, text: String }
fn plan_suggestions() -> Vec<Sug> {
    let s = st();
    let mut out: Vec<(i64, f64, Sug)> = vec![];
    for m in topics::my_mods(&s) {
        for t in &m.topics {
            if t.level < 1 { continue; }
            let age = t.revised.as_deref().filter(|r| !r.is_empty()).map(days_since).unwrap_or(999.0);
            let over = age - REVIEW_GAP[t.level.min(4) as usize];
            let planned = s.plan.iter().any(|p| p.topic_id == t.id);
            if over >= 0.0 && !planned { out.push((t.level, over, Sug { code: t.code.clone(), title: t.title.clone(), id: t.id.clone(), subject: m.subject.clone(), level: t.level, text: topics::revised_text(t) })); }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)));
    out.into_iter().take(5).map(|x| x.2).collect()
}
pub fn after_plan() { render_plan(); side::render_up_next(); }
fn add_slot(day: i64, subject_id: String, text: String, mins: i64, topic_id: String, start: Option<i64>) {
    sm(|s| s.plan.push(Slot { id: uid(), day, subject_id, text, mins, topic_id, done_week: String::new(), start, gen: None, extra: Extra::new() }));
    persist(); after_plan();
}
/// The block running now, or the next one still to come today (for Up next).
pub fn tt_next(s: &State) -> Option<(Slot, bool)> {
    let (d, now, wk) = (today_idx(), now_mins(), week_key());
    let mut list: Vec<&Slot> = s.plan.iter().filter(|p| p.day == d && p.timed() && p.done_week != wk && p.end() > now).collect();
    list.sort_by_key(|p| p.st());
    list.first().map(|p| ((*p).clone(), p.st() <= now))
}

/* builder */
fn tt_day_on(s: &State, i: i64) -> bool { (s.settings.i("ttDays") >> i) & 1 == 1 }
fn tt_skip(s: &State) -> Vec<String> { let v = s.u("ttSkip"); if v.is_empty() { vec![] } else { v.split(',').map(String::from).collect() } }
fn tt_subjects(s: &State) -> Vec<Subject> { let skip = tt_skip(s); s.subjects.iter().filter(|x| !skip.contains(&x.id)).cloned().collect() }
/// Block start times inside each chosen day's free time, stepping round any slot you added yourself.
fn tt_free_slots(s: &State) -> Vec<(i64, i64)> {
    let mut out = vec![];
    let (block, brk) = (s.settings.i("ttBlock"), s.settings.i("ttBreak"));
    for d in 0..7 {
        if !tt_day_on(s, d) { continue; }
        let (mut t, to) = if d < 5 { (s.settings.i("ttWdFrom"), s.settings.i("ttWdTo")) } else { (s.settings.i("ttWeFrom"), s.settings.i("ttWeTo")) };
        let mine: Vec<&Slot> = s.plan.iter().filter(|p| p.gen.is_none() && p.day == d && p.timed()).collect();
        while t + block <= to {
            let at = t;
            let clash = mine.iter().filter(|p| p.st() < at + block && p.end() > at).map(|p| p.end()).max().unwrap_or(0);
            if clash != 0 { t = clash + brk; continue; }
            out.push((d, t));
            t += block + brk;
        }
    }
    out
}
fn subject_topics<'a>(s: &'a State, x: &Subject) -> Vec<&'a Topic> {
    let n = x.name.to_lowercase();
    s.modules.iter().filter(|m| m.subject.to_lowercase() == n).flat_map(|m| m.topics.iter()).collect()
}
/// A share of 1 when every rated topic is Nailed it, 2 for Confident, 3 for Getting there, 4 for Shaky. A subject with nothing rated counts as Confident.
fn tt_weight(s: &State, x: &Subject) -> f64 {
    let r: Vec<i64> = subject_topics(s, x).iter().filter(|t| t.level > 0).map(|t| t.level).collect();
    if r.is_empty() { 2.0 } else { 5.0 - r.iter().sum::<i64>() as f64 / r.len() as f64 }
}
/// Rated topics, weakest first, then the longest overdue (the same order as the suggestions).
fn tt_topic_queue(s: &State, x: &Subject) -> Vec<Topic> {
    let mut v: Vec<(f64, &Topic)> = subject_topics(s, x).into_iter().filter(|t| t.level > 0)
        .map(|t| (t.revised.as_deref().filter(|r| !r.is_empty()).map(days_since).unwrap_or(999.0) - REVIEW_GAP[t.level.min(4) as usize], t)).collect();
    v.sort_by(|a, b| a.1.level.cmp(&b.1.level).then(b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal)));
    v.into_iter().map(|x| x.1.clone()).collect()
}
fn tt_build() {
    let subs = tt_subjects(&st());
    if subs.is_empty() { toast("Pick at least one subject."); pulse(&by_id("tt-subjects"), "nope"); return; }
    let before = st().plan.clone();
    sm(|s| s.plan.retain(|p| p.gen.is_none()));
    let (slots, block) = { let s = st(); (tt_free_slots(&s), s.settings.i("ttBlock")) };
    if slots.is_empty() { sm(|s| s.plan = before); toast("There is no room for a block. Widen the times or shorten the blocks."); return; }
    let (w, mut queues, mut taken): (Vec<f64>, Vec<Vec<Topic>>, HashSet<String>) = {
        let s = st();
        (subs.iter().map(|x| tt_weight(&s, x)).collect(), subs.iter().map(|x| tt_topic_queue(&s, x)).collect(), s.plan.iter().filter(|p| !p.topic_id.is_empty()).map(|p| p.topic_id.clone()).collect())
    };
    let tot: f64 = w.iter().sum();
    let want: Vec<f64> = w.iter().map(|x| slots.len() as f64 * x / tot).collect();
    let mut got = vec![0.0; subs.len()];
    let (mut day, mut on_day, mut prev): (i64, HashMap<usize, f64>, i64) = (-1, HashMap::new(), -1);
    let mut new_slots = vec![];
    // Each block goes to the subject furthest behind its share, avoiding a repeat on the same day and back-to-back blocks.
    for (sd, sstart) in &slots {
        if *sd != day { day = *sd; on_day.clear(); }
        let (mut best, mut top) = (0usize, f64::NEG_INFINITY);
        for i in 0..subs.len() {
            let score = want[i] - got[i] - 100.0 * on_day.get(&i).copied().unwrap_or(0.0) - if i as i64 == prev { 50.0 } else { 0.0 };
            if score > top { top = score; best = i; }
        }
        got[best] += 1.0;
        *on_day.entry(best).or_insert(0.0) += 1.0;
        prev = best as i64;
        let q = &mut queues[best];
        let mut t: Option<Topic> = None;
        while !q.is_empty() && t.is_none() { let c = q.remove(0); if !taken.contains(&c.id) { t = Some(c); } }
        if let Some(t) = &t { taken.insert(t.id.clone()); }
        new_slots.push(Slot {
            id: uid(), day: *sd, start: Some(*sstart), mins: block, subject_id: subs[best].id.clone(),
            text: t.as_ref().map(|t| format!("{} {}", t.code, t.title)).unwrap_or_default(), topic_id: t.map(|t| t.id).unwrap_or_default(),
            done_week: String::new(), gen: Some(1), extra: Extra::new(),
        });
    }
    sm(|s| { s.plan.extend(new_slots); s.ui.set("planView", "grid"); });
    into::<web_sys::HtmlDetailsElement>(by_id("tt-build")).set_open(false);
    persist(); after_plan();
    let n = slots.len();
    toast_undo(&format!("Timetable built: {} blocks, {} a week.", n, fmt_dur((n as i64 * block * 60) as f64)), move || { sm(|s| s.plan = before); persist(); after_plan(); });
}
const TT_TIMES: [(&str, &str, bool); 4] = [("tt-wd-from", "ttWdFrom", false), ("tt-wd-to", "ttWdTo", true), ("tt-we-from", "ttWeFrom", false), ("tt-we-to", "ttWeTo", true)];
fn render_build() {
    let s = st();
    for (id, k, to) in TT_TIMES { fill_times(&sel(id), if to { 390 } else { 360 }, if to { 1440 } else { 1410 }, 30, Some(s.settings.i(k)), None); }
    fill_nums(&sel("tt-block"), &BLOCKS, s.settings.i("ttBlock"));
    fill_nums(&sel("tt-break"), &BREAKS, s.settings.i("ttBreak"));
    let days = by_id("tt-days");
    clear(&days);
    for (i, n) in DAY_NAMES.iter().enumerate() {
        let b = el("button").a("type", "button").a("aria-pressed", if tt_day_on(&s, i as i64) { "true" } else { "false" }).t(n);
        let b2 = b.clone();
        on(&b, "click", move |_| {
            sm(|s| { let v = s.settings.i("ttDays") ^ (1 << i); s.settings.set("ttDays", v as f64); });
            pressed(&b2, tt_day_on(&st(), i as i64));
            persist(); tt_preview();
        });
        let _ = days.append_child(&b);
    }
    let subs = by_id("tt-subjects");
    clear(&subs);
    let skip = tt_skip(&s);
    for x in &s.subjects {
        let b = el("button").a("type", "button").a("aria-pressed", if skip.contains(&x.id) { "false" } else { "true" }).t(&x.name).a("title", &subject_label(x));
        let (b2, id) = (b.clone(), x.id.clone());
        on(&b, "click", move |_| {
            let on_ = attr(&b2, "aria-pressed") == "true";
            sm(|s| {
                let mut k: Vec<String> = tt_skip(s).into_iter().filter(|i| *i != id && s.subject(i).is_some()).collect();
                if on_ { k.push(id.clone()); }
                s.ui.set("ttSkip", &k.join(","));
            });
            pressed(&b2, !on_);
            persist(); tt_preview();
        });
        let _ = subs.append_child(&b);
    }
    if s.subjects.is_empty() { let _ = subs.append_child(&el("span").c("note").t("No subjects. Add one in Settings.")); }
    hide(&by_id("tt-clear"), !s.plan.iter().any(|p| p.gen.is_some()));
    drop(s);
    tt_preview();
}
fn tt_preview() {
    let s = st();
    let n = tt_free_slots(&s).len();
    let k = tt_subjects(&s).len();
    set_text(&by_id("tt-preview"), &if k == 0 { "Pick at least one subject.".into() } else if n > 0 { format!("{}{} · {} a week", n, if n == 1 { " block" } else { " blocks" }, fmt_dur((n as i64 * s.settings.i("ttBlock") * 60) as f64)) } else { "No room for a block with these times.".into() });
    set_disabled(&by_id("tt-go"), n == 0 || k == 0);
}

/* the timetable grid */
/// Slots that overlap on the same day sit side by side: lane, and the number of lanes in that group.
fn lanes(list: &[&Slot]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = vec![];
    let (mut group, mut ends, mut group_end): (Vec<usize>, Vec<i64>, i64) = (vec![], vec![], -1);
    for p in list {
        if p.st() >= group_end { for &g in &group { out[g].1 = ends.len(); } group.clear(); ends.clear(); }
        let mut l = 0;
        while l < ends.len() && ends[l] > p.st() { l += 1; }
        if l < ends.len() { ends[l] = p.end(); } else { ends.push(p.end()); }
        group_end = group_end.max(p.end());
        group.push(out.len());
        out.push((l, 1));
    }
    for &g in &group { out[g].1 = ends.len(); }
    out
}
struct Seg { from: i64, to: i64, y: f64, gap: bool }
struct Scale { segs: Vec<Seg>, height: f64, top: f64, hi: i64 }
impl Scale {
    /// The time at a height, for a click on empty space.
    fn m(&self, px: f64) -> f64 {
        for g in &self.segs {
            let h = if g.gap { GAP } else { (g.to - g.from) as f64 * PPM };
            if px < g.y + h { return if g.gap { g.to as f64 } else { g.from as f64 + (px - g.y).max(0.0) / PPM }; }
        }
        self.hi as f64
    }
    fn y(&self, m: i64) -> f64 {
        for g in &self.segs {
            if m < g.to { return jround(g.y + (m - g.from).max(0) as f64 * if g.gap { GAP / (g.to - g.from) as f64 } else { PPM }); }
        }
        jround(self.top)
    }
}
/// Hour bands from lo to hi. Two or more empty hours in a row (school, say) fold into one thin band, so the evening and weekend blocks are not miles apart.
fn tt_scale(tm: &[&Slot], lo: i64, hi: i64) -> Scale {
    let mut used = HashSet::new();
    for p in tm { let mut k = p.st().div_euclid(60); while k * 60 < p.end() { used.insert(k); k += 1; } }
    let (mut segs, mut top) = (vec![], 0.0);
    let mut h = lo / 60;
    while h < hi / 60 {
        let mut run = 0;
        if !tm.is_empty() { while h + run < hi / 60 && !used.contains(&(h + run)) { run += 1; } }
        if run >= 2 { segs.push(Seg { from: h * 60, to: (h + run) * 60, y: top, gap: true }); top += GAP; h += run; }
        else { segs.push(Seg { from: h * 60, to: h * 60 + 60, y: top, gap: false }); top += 60.0 * PPM; h += 1; }
    }
    Scale { segs, height: jround(top), top, hi }
}
pub fn render_grid() {
    let s = st();
    let (bx, wk, ti, now_m, mon) = (by_id("tt"), week_key(), today_idx(), now_mins(), monday_of(&now()));
    let tm: Vec<&Slot> = s.plan.iter().filter(|p| p.timed()).collect();
    let loose: Vec<&Slot> = s.plan.iter().filter(|p| !p.timed()).collect();
    let (mut lo, mut hi) = (1440, 0);
    for p in &tm { lo = lo.min(p.st()); hi = hi.max(p.end()); }
    if tm.is_empty() { lo = 16 * 60; hi = 20 * 60; }
    lo = lo.div_euclid(60) * 60;
    hi = ((hi.min(1440) as f64) / 60.0).ceil() as i64 * 60;
    let sc = tt_scale(&tm, lo, hi);
    clear(&bx);
    let _ = bx.set_attribute("style", &format!("--h:{}px", ns(sc.height)));
    let head = el("div").c("tt-head").k(&el("span"));
    let body = el("div").c("tt-body");
    let axis = el("div").c("tt-axis").a("aria-hidden", "true");
    for g in &sc.segs {
        let _ = body.append_child(&el("i").c(if g.gap { "tt-gap" } else { "tt-line" }).s(&format!("top:{}px{}", ns(jround(g.y)), if g.gap { format!(";height:{}px", ns(GAP)) } else { String::new() }))
            .a("aria-hidden", "true").a("title", &if g.gap { format!("Nothing planned {} to {}", hhmm(g.from), hhmm(g.to)) } else { String::new() }));
        let _ = axis.append_child(&el("span").s(&format!("top:{}px", ns(jround(g.y)))).t(&hhmm(g.from)));
    }
    let _ = body.append_child(&el("i").c("tt-line").s(&format!("top:{}px", ns(sc.height))).a("aria-hidden", "true"));
    let _ = axis.append_child(&el("span").s(&format!("top:{}px", ns(sc.height))).t(&hhmm(hi)));
    let _ = body.append_child(&axis);
    let any = el("div").c("tt-any").k(&el("span").c("label").t("Any time"));
    let sc = std::rc::Rc::new(sc);
    let block = s.settings.i("ttBlock");
    for i in 0..7i64 {
        let mut mine: Vec<&Slot> = tm.iter().copied().filter(|p| p.day == i).collect();
        mine.sort_by(|a, b| a.st().cmp(&b.st()).then(a.mins.cmp(&b.mins)));
        let free: Vec<&Slot> = loose.iter().copied().filter(|p| p.day == i).collect();
        let mins: i64 = mine.iter().chain(free.iter()).map(|p| p.mins).sum();
        let _ = head.append_child(&el("div").c(if i == ti { "tt-day today" } else { "tt-day" })
            .k(&el("b").t(&format!("{} {}", DAY_NAMES[i as usize], add_days(&mon, i as i32).get_date())))
            .k(&el("span").c("num").t(&if mins > 0 { fmt_dur((mins * 60) as f64) } else { String::new() })));
        let col = el("div").c(if i == ti { "tt-col today" } else { "tt-col" });
        for (p, (l, n)) in mine.iter().zip(lanes(&mine)) {
            let sj = s.subject(&p.subject_id);
            let done = p.done_week == wk;
            let live = i == ti && p.st() <= now_m && now_m < p.end();
            let hpx = (sc.y(p.end().min(hi)) - sc.y(p.st()) - 2.0).max(14.0);
            let range = format!("{}–{}", hhmm(p.st()), hhmm(p.end()));
            let what = if sj.is_some() { p.text.clone() } else { String::new() };
            let name = slot_name(&s, p);
            let cls = format!("tt-slot{}{}{}{}", if done { " done" } else { "" }, if live { " now" } else { "" }, if hpx < 44.0 { " short" } else { "" }, if hpx < 28.0 { " tiny" } else { "" });
            let id = p.id.clone();
            let b = el("button").a("type", "button").c(&cls)
                .s(&format!("top:{}px;height:{}px;--l:{};--n:{};--c:{}", ns(sc.y(p.st())), ns(hpx), l, n, subject_colour(sj)))
                .a("title", &format!("{} {}{}", range, name, if what.is_empty() { String::new() } else { format!(": {what}") }))
                .a("aria-label", &format!("{} {} to {}, {}{}{}", DAYS[i as usize], hhmm(p.st()), hhmm(p.end()), name, if what.is_empty() { String::new() } else { format!(", {what}") }, if done { ", done" } else { "" }))
                .k(&el("span").c("tt-time").t(&range))
                .k(&el("span").c("tt-subj").t(&format!("{}{}", if done { "✓ " } else { "" }, name)))
                .k(&el("span").c("tt-what").t(&what))
                .on("click", move |_| open_slot_id(&id));
            let _ = col.append_child(&b);
        }
        set_title(&col, "Click an empty space to add a slot");
        {
            let (c2, sc2) = (col.clone(), sc.clone());
            on(&col, "click", move |e| {
                let me: web_sys::MouseEvent = e.unchecked_into();
                if me.target().map(|t| t.unchecked_into::<web_sys::Element>() != c2).unwrap_or(true) { return; }
                let at = ((sc2.m(me.offset_y() as f64) / 15.0).floor() as i64 * 15).min(1425);
                open_slot(Slot { id: uid(), day: i, start: Some(at), mins: block, ..Default::default() }, true);
            });
        }
        if i == ti && now_m >= lo && now_m <= hi { let _ = col.append_child(&el("i").c("tt-now").s(&format!("top:{}px", ns(sc.y(now_m)))).a("aria-hidden", "true")); }
        let _ = body.append_child(&col);
        let cell = el("div").c("tt-any-day");
        for p in &free {
            let sj = s.subject(&p.subject_id);
            let done = p.done_week == wk;
            let what = if sj.is_some() { p.text.clone() } else { String::new() };
            let name = slot_name(&s, p);
            let id = p.id.clone();
            let _ = cell.append_child(&el("button").a("type", "button").c(if done { "tt-chip done" } else { "tt-chip" }).s(&format!("--c:{}", subject_colour(sj)))
                .a("title", &format!("{}{} · {} min", name, if what.is_empty() { String::new() } else { format!(": {what}") }, p.mins))
                .x(&format!("{}{} · {}m", if done { "✓ " } else { "" }, name, p.mins)).on("click", move |_| open_slot_id(&id)));
        }
        let _ = any.append_child(&cell);
    }
    let _ = bx.append_child(&head);
    let _ = bx.append_child(&body);
    if !loose.is_empty() { let _ = bx.append_child(&any); }
    // On a narrow screen the grid scrolls sideways: start with today in view.
    if let Some(wrap) = bx.parent_element() {
        let bk = kids(&body);
        let tc = bk.get((bk.len() as i64 - 7 + ti) as usize).cloned();
        if let Some(tc) = tc {
            if !lm(|l| l.tt_scrolled) && wrap.scroll_width() > wrap.client_width() {
                lm(|l| l.tt_scrolled = true);
                let x = tc.get_bounding_client_rect().left() - wrap.get_bounding_client_rect().left() - axis.unchecked_ref::<web_sys::HtmlElement>().offset_width() as f64;
                wrap.set_scroll_left(x.max(0.0) as i32);
            }
        }
    }
    set_text(&by_id("tt-note"), if !tm.is_empty() { "Click a block to move it, change it, tick it off or start the timer. Click an empty space to add a slot there." } else { "No slots with a start time yet. Add one above, or let Orbit build a timetable for you." });
    set_text(&by_id("tt-print-title"), &format!("Revision timetable · week of {}", ldate(&mon, &[("day", "numeric"), ("month", "long"), ("year", "numeric")])));
}
fn plan_list<'a>(s: &'a mut State, _: &str) -> Option<&'a mut Vec<Slot>> { Some(&mut s.plan) }
fn pick_subject_and_study(id: String) { sm(|s| s.ui.set("subjectId", &id)); persist(); shell::set_view("study"); study::render_timer(); }
fn render_list() {
    let s = st();
    let (wk, bx, ti) = (week_key(), by_id("plan-days"), today_idx());
    clear(&bx);
    for (i, name) in DAYS.iter().enumerate() {
        let mut slots: Vec<&Slot> = s.plan.iter().filter(|p| p.day == i as i64).collect();
        slots.sort_by_key(|p| if p.timed() { p.st() } else { 1440 });
        let mins: i64 = slots.iter().map(|p| p.mins).sum();
        let head = el("div").c("row-between").k(&el("span").c("label").t(&format!("{}{}", name, if i as i64 == ti { " · today" } else { "" })))
            .k(&el("span").c("label num").t(&if slots.is_empty() { String::new() } else { fmt_dur((mins * 60) as f64) }));
        let ul = el("ul");
        if slots.is_empty() { let _ = ul.append_child(&el("li").c("empty").t("Nothing planned.")); }
        for p in slots {
            let sj = s.subject(&p.subject_id);
            let done = p.done_week == wk;
            let cb = input(el("input").a("type", "checkbox").a("id", &format!("plan-{}", p.id)));
            cb.set_checked(done);
            {
                let (c2, id, wk) = (cb.clone(), p.id.clone(), wk.clone());
                on(&cb, "change", move |_| { let v = if c2.checked() { wk.clone() } else { String::new() }; sm(|s| if let Some(p) = s.plan.iter_mut().find(|p| p.id == id) { p.done_week = v; }); persist(); after_plan(); });
            }
            let lab = el("label").k(&cb);
            if p.timed() { let _ = lab.append_child(&el("span").c("time").t(&hhmm(p.st()))); }
            let _ = lab.append_child(&el("span").c("t").t(if !p.text.is_empty() { &p.text } else { sj.map(|x| x.name.as_str()).unwrap_or("Revision") }));
            let li = el("li").c(if done { "row task done" } else { "row task" }).k(&lab).k(&el("span").c("tag").t(&format!("{} min", p.mins)));
            if let Some(sj) = sj {
                let _ = li.append_child(&el("span").c("tag").t(&sj.name).a("title", &subject_label(sj)));
                let sid = sj.id.clone();
                let _ = li.append_child(&el("button").a("type", "button").c("btn plain").t("Start").on("click", move |_| pick_subject_and_study(sid.clone())));
            }
            let id = p.id.clone();
            let _ = li.append_child(&el("button").a("type", "button").c("x").a("title", "Delete").a("aria-label", "Delete slot").t("×")
                .on("click", move |_| remove_with_undo(plan_list, "", &id, "Slot removed.", after_plan)));
            let _ = ul.append_child(&li);
        }
        let _ = bx.append_child(&el("div").k(&head).k(&el("div").c("block").k(&ul)));
    }
}
pub fn render_plan() {
    let (pv, any_timed) = { let s = st(); (if s.u("planView") == "list" { "list" } else { "grid" }, s.plan.iter().any(|p| p.timed())) };
    for b in kids(&by_id("plan-seg")) { pressed(&b, attr(&b, "data-pv") == pv); }
    hide(&by_id("tt-box"), pv != "grid");
    hide(&by_id("plan-days"), pv != "list");
    hide(&by_id("tt-print"), pv != "grid");
    set_disabled(&by_id("tt-ics"), !any_timed);
    let dsel = sel("plan-day");
    if dsel.options().length() == 0 { fill_days(&dsel, today_idx()); }
    if sel("plan-start").options().length() == 0 { fill_times(&sel("plan-start"), 360, 1425, 15, None, Some("Any time")); }
    fill_plan_subjects(&sel("plan-subject"), &sel("plan-subject").value());
    if !lm(|l| l.build_opened) { lm(|l| l.build_opened = true); into::<web_sys::HtmlDetailsElement>(by_id("tt-build")).set_open(!any_timed); }   // open the builder on a first visit with no timetable yet
    render_build();
    if pv == "grid" { render_grid(); } else { render_list(); }
    let sug = plan_suggestions();
    let sl = by_id("plan-suggest");
    clear(&sl);
    hide(&by_id("plan-suggest-box"), sug.is_empty());
    for r in sug {
        let sid = st().subjects.iter().filter(|x| x.name == r.subject).last().map(|x| x.id.clone()).unwrap_or_default();
        let (text, tid) = (format!("{} {}", r.code, r.title), r.id.clone());
        let t2 = text.clone();
        let add = el("button").a("type", "button").c("btn plain").t("Add")
            .on("click", move |_| add_slot(num_str(&sel("plan-day").value()) as i64, sid.clone(), t2.clone(), 30, tid.clone(), start_val(&sel("plan-start"))));
        let _ = sl.append_child(&el("li").c("row").k(&el("span").c("grow").x(&text).k(&el("span").c("sec").t(&format!("{} · {} · {}", r.subject, LEVELS[r.level.clamp(0, 4) as usize], r.text)))).k(&add));
    }
}

/* calendar file (iCalendar, RFC 5545): one weekly event per timed slot, starting this week, at local time, with a reminder */
pub fn ics_text(s: &str) -> String { s.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace("\r\n", "\\n").replace(['\n', '\r'], "\\n") }
/// Lines longer than 75 bytes (UTF-8) continue on the next line after a space; never splits a character.
pub fn ics_fold(line: &str) -> String {
    let (mut out, mut n) = (String::new(), 0);
    for ch in line.chars() {
        let b = ch.len_utf8();
        if n + b > 75 { out.push_str("\r\n "); n = 1; }
        out.push(ch);
        n += b;
    }
    out
}
fn ics_stamp(d: &js_sys::Date, utc: bool) -> String {
    let p = |n: u32| pad(n as f64);
    if utc { format!("{}{}{}T{}{}{}Z", d.get_utc_full_year(), p(d.get_utc_month() + 1), p(d.get_utc_date()), p(d.get_utc_hours()), p(d.get_utc_minutes()), p(d.get_utc_seconds())) }
    else { format!("{}{}{}T{}{}00", d.get_full_year(), p(d.get_month() + 1), p(d.get_date()), p(d.get_hours()), p(d.get_minutes())) }
}
fn export_ics() {
    let s = st();
    let list: Vec<&Slot> = s.plan.iter().filter(|p| p.timed()).collect();
    let mon = monday_of(&now());
    let stamp = ics_stamp(&now(), true);
    if list.is_empty() { toast("Add a slot with a start time first."); return; }
    let mut l: Vec<String> = ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//Orbit//Revision timetable//EN", "CALSCALE:GREGORIAN", "X-WR-CALNAME:Revision timetable"].iter().map(|x| x.to_string()).collect();
    for p in &list {
        let sj = s.subject(&p.subject_id);
        let a = add_days(&mon, p.day as i32);
        a.set_hours(0); a.set_minutes(p.st() as u32); a.set_seconds(0); a.set_milliseconds(0);
        let z = js_sys::Date::new(&a.get_time().into());
        z.set_minutes(z.get_minutes() + p.mins as u32);
        let uidv: String = p.id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
        let name = slot_name(&s, p);
        let summary = format!("{}{}", name, if sj.is_some() && !p.text.is_empty() { format!(": {}", p.text) } else { String::new() });
        for x in ["BEGIN:VEVENT".into(), format!("UID:{uidv}@orbit"), format!("DTSTAMP:{stamp}"), format!("DTSTART:{}", ics_stamp(&a, false)), format!("DTEND:{}", ics_stamp(&z, false)), "RRULE:FREQ=WEEKLY".into(),
            format!("SUMMARY:{}", ics_text(&summary)), format!("DESCRIPTION:{}", ics_text("From your Orbit revision timetable.")),
            "BEGIN:VALARM".into(), "ACTION:DISPLAY".into(), format!("DESCRIPTION:{}", ics_text(&name)), "TRIGGER:-PT10M".into(), "END:VALARM".into(), "END:VEVENT".into()] { l.push(x); }
    }
    l.push("END:VCALENDAR".into());
    let body = l.iter().map(|x| ics_fold(x)).collect::<Vec<_>>().join("\r\n") + "\r\n";
    let n = list.len();
    drop(s);
    if download("revision-timetable.ics", "text/calendar", &body) {
        toast(&format!("Calendar file downloaded: {}{} Open it to add them to your calendar.", n, if n == 1 { " weekly event." } else { " weekly events." }));
    } else { toast("This browser could not create the calendar file."); }
}

/* editing one slot */
fn open_slot_id(id: &str) { let p = st().plan.iter().find(|p| p.id == id).cloned(); if let Some(p) = p { open_slot(p, false); } }
fn open_slot(p: Slot, is_new: bool) {
    let d = dlg("slot-sheet");
    let name = slot_name(&st(), &p);
    set_text(&by_id("slot-title"), if is_new { "New slot" } else { &name });
    hide(&by_id("slot-del"), is_new);
    hide(&by_id("slot-done-row"), is_new);
    fill_days(&sel("slot-day"), p.day);
    fill_times(&sel("slot-start"), 360, 1425, 15, if p.timed() { p.start } else { None }, Some("Any time"));
    inp("slot-mins").set_value(&p.mins.to_string());
    fill_plan_subjects(&sel("slot-subject"), &p.subject_id);
    inp("slot-text").set_value(&p.text);
    inp("slot-done").set_checked(p.done_week == week_key());
    hide(&by_id("slot-go"), is_new || st().subject(&p.subject_id).is_none());
    lm(|l| l.slot = Some(if is_new { SlotEdit::New(p) } else { SlotEdit::Old(p.id.clone()) }));
    let _ = d.show_modal();
    if is_new { focus(&by_id("slot-subject")); }
}
fn editing_slot() -> Option<Slot> {
    let e = lm(|l| match &l.slot { Some(SlotEdit::New(p)) => Some(Ok(p.clone())), Some(SlotEdit::Old(id)) => Some(Err(id.clone())), None => None })?;
    match e { Ok(p) => Some(p), Err(id) => st().plan.iter().find(|p| p.id == id).cloned() }
}

pub fn bind() {
    for (id, k, _) in TT_TIMES { on_id(id, "change", move |_| { let v = num_str(&sel(id).value()); sm(|s| s.settings.set(k, v)); persist(); tt_preview(); }); }
    for (id, k) in [("tt-block", "ttBlock"), ("tt-break", "ttBreak")] { on_id(id, "change", move |_| { let v = num_str(&sel(id).value()); sm(|s| s.settings.set(k, v)); persist(); tt_preview(); }); }
    on_id("tt-go", "click", |_| {
        let n = st().plan.iter().filter(|p| p.gen.is_some()).count();
        if n == 0 { tt_build(); return; }
        confirm_sheet("Rebuild your timetable?", &format!("This replaces the {}{} the builder made last time, ticks included. Slots you added yourself stay.", n, if n == 1 { " block" } else { " blocks" }), "Rebuild", tt_build);
    });
    on_id("tt-clear", "click", |_| {
        let before = st().plan.clone();
        sm(|s| s.plan.retain(|p| p.gen.is_none()));
        let n = before.len() - st().plan.len();
        persist(); after_plan();
        toast_undo(&format!("{}{}", n, if n == 1 { " built slot removed." } else { " built slots removed." }), move || { sm(|s| s.plan = before); persist(); after_plan(); });
    });
    for b in kids(&by_id("plan-seg")) {
        let v = attr(&b, "data-pv");
        on(&b, "click", move |_| { sm(|s| s.ui.set("planView", &v)); persist(); render_plan(); });
    }
    on_id("tt-print", "click", |_| { let _ = win().print(); });
    on_id("tt-ics", "click", |_| export_ics());
    on_id("plan-form", "submit", |e| {
        e.prevent_default();
        let text = inp("plan-text").value().trim().to_string();
        let mins = clamp_mins(num_str(&inp("plan-mins").value()));
        let stv = start_val(&sel("plan-start"));
        let subj = sel("plan-subject").value();
        if text.is_empty() && subj.is_empty() { focus(&by_id("plan-text")); return; }
        add_slot(num_str(&sel("plan-day").value()) as i64, subj, text, mins, String::new(), stv);
        inp("plan-text").set_value("");
        if let Some(st_) = stv {   // ready for the next slot straight after
            let next = ((st_ + mins) as f64 / 15.0).ceil() as i64 * 15;
            if next <= 1425 { sel("plan-start").set_value(&next.to_string()); }
        }
    });
    on_id("slot-sheet", "close", |_| lm(|l| l.slot = None));
    on_id("slot-close", "click", |_| dlg("slot-sheet").close());
    on_id("slot-form", "submit", |e| {
        e.prevent_default();
        let Some(mut p) = editing_slot() else { return };
        let is_new = lm(|l| matches!(l.slot, Some(SlotEdit::New(_))));
        let was = (p.day, p.start, p.mins, p.subject_id.clone(), p.text.clone());
        let was_topic = (p.subject_id.clone(), p.text.clone());
        p.day = num_str(&sel("slot-day").value()) as i64;
        p.start = start_val(&sel("slot-start"));
        p.mins = clamp_mins(num_str(&inp("slot-mins").value()));
        p.subject_id = sel("slot-subject").value();
        p.text = inp("slot-text").value().trim().to_string();
        p.done_week = if inp("slot-done").checked() { week_key() } else { String::new() };
        if (p.subject_id.clone(), p.text.clone()) != was_topic { p.topic_id = String::new(); }
        if (p.day, p.start, p.mins, p.subject_id.clone(), p.text.clone()) != was { p.gen = None; }   // a built block you change by hand is yours now, so a rebuild leaves it alone
        sm(|s| if is_new { s.plan.push(p); } else if let Some(q) = s.plan.iter_mut().find(|q| q.id == p.id) { *q = p; });
        dlg("slot-sheet").close();
        persist(); after_plan();
    });
    on_id("slot-go", "click", |_| {
        let sid = editing_slot().and_then(|p| st().subject(&p.subject_id).map(|x| x.id.clone()));
        dlg("slot-sheet").close();
        if let Some(id) = sid { pick_subject_and_study(id); }
    });
    on_id("slot-del", "click", |_| {
        let p = editing_slot();
        dlg("slot-sheet").close();
        if let Some(p) = p { remove_with_undo(plan_list, "", &p.id, "Slot removed.", after_plan); }
    });
}
