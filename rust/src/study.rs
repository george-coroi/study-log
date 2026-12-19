// Study: the timer engine (Pomodoro, timer, stopwatch), today's sessions and the streak.
use crate::prelude::*;
use std::collections::HashMap;

pub const TILES: usize = 60; // timer ring: one square tile per minute-mark
pub const STREAK_MIN: f64 = 1800.0; // a day counts toward the streak once you have studied this many seconds

pub fn elapsed() -> f64 { let s = st(); let t = &s.timer; t.elapsed_ms + if t.running { now_ms() - t.started_at } else { 0.0 } }
pub fn has_progress() -> bool { elapsed() > 0.0 }
pub fn is_countdown() -> bool { st().timer.mode != "stopwatch" }
pub fn is_focus() -> bool { let s = st(); s.timer.mode != "pomodoro" || s.timer.phase == "focus" }
pub fn running() -> bool { st().timer.running }

pub fn set_mode(m: &str) {
    if has_progress() || st().timer.mode == m { return; }
    sm(|s| { s.timer = new_timer(m, &s.settings); s.ui.set("mode", m); });
    persist(); render_timer(); update_clock();
}
pub fn start() {
    side::unlock_audio();
    if running() { return; }
    sm(|s| { s.timer.running = true; s.timer.started_at = now_ms(); });
    persist(); render_timer(); update_clock();
}
pub fn pause() {
    let e = elapsed();
    sm(|s| { s.timer.elapsed_ms = e; s.timer.running = false; });
    persist(); render_timer(); update_clock();
}
pub fn reset_current() {
    sm(|s| { let t = &mut s.timer; t.elapsed_ms = 0.0; t.running = false; t.started_at = 0.0; t.target_sec = target_for(&t.mode, &t.phase, &s.settings); });
    persist(); render_timer(); update_clock();
}
pub fn advance() {
    sm(|s| {
        if s.timer.mode == "pomodoro" {
            if s.timer.phase == "focus" { s.timer.cycle += 1.0; s.timer.phase = if s.timer.cycle % s.n("every") == 0.0 { "long".into() } else { "short".into() }; }
            else { s.timer.phase = "focus".into(); }
        }
    });
    reset_current();
}
fn add_session(sec: f64) -> bool {
    let (subject, act) = { let s = st(); (s.subject(s.u("subjectId")).cloned(), s.activity(s.u("activityId")).cloned()) };
    let Some(subject) = subject else { toast("Choose a subject first. Add one in Settings if the list is empty."); pulse(&by_id("t-subject"), "nope"); return false };
    let Some(act) = act else { toast("Choose an activity first."); pulse(&by_id("t-activity"), "nope"); return false };
    let at: String = now().to_iso_string().into();
    sm(|s| {
        let mut extra = Extra::new();
        extra.insert("mode".into(), s.timer.mode.clone().into());
        s.sessions.push(Session { id: uid(), subject_id: subject.id.clone(), activity_id: act.id.clone(), at, seconds: sec, extra });
    });
    persist(); shell::render_all();
    // end on a win: the new session lands in the list and today's total bumps
    if let Some(row) = by_id("today-list").first_element_child() { pulse(&row, "win"); }
    pulse(&by_id("today-big"), "win");
    toast(&format!("{} session saved: {} of {}.", act.name, fmt_dur(sec), subject.name));
    let fresh = side::newly_unlocked(sec);
    if !fresh.is_empty() { timeout(2400, move || toast(&format!("New animal in your pocket zoo: {}.", fresh.join(", ")))); }
    true
}
pub fn finish_and_save() {
    if !is_focus() { advance(); return; }
    let mut sec = jround(elapsed() / 1000.0);
    let target = st().timer.target_sec;
    if is_countdown() { sec = sec.min(target); }
    if sec < 1.0 { toast("Nothing to save yet."); return; }
    if add_session(sec) {
        if st().timer.mode == "pomodoro" && sec >= target { advance(); } else { reset_current(); }
    }
}
pub fn reset_clicked() {
    if has_progress() && elapsed() >= 60000.0 {
        confirm_sheet("Discard this session?", "The time you have logged so far will not be saved.", "Discard", reset_current);
        return;
    }
    reset_current();
}
fn complete() {
    sm(|s| { let t = &mut s.timer; t.elapsed_ms = t.target_sec * 1000.0; t.running = false; t.started_at = 0.0; });
    side::beep();
    if is_focus() {
        let target = st().timer.target_sec;
        if add_session(target) { advance(); } else { persist(); render_timer(); update_clock(); }
    } else {
        toast("Break over. Press Start when you are ready to focus.");
        advance();
    }
}
pub fn tick() {
    let done = { let s = st(); s.timer.running && s.timer.mode != "stopwatch" } && elapsed() >= st().timer.target_sec * 1000.0;
    if done { complete(); }
    update_clock();
}
pub fn update_clock() {
    let el_ = elapsed();
    let (mode, target, is_run) = { let s = st(); (s.timer.mode.clone(), s.timer.target_sec, s.timer.running) };
    let (sec, frac) = if mode == "stopwatch" { ((el_ / 1000.0).floor(), (el_ % 3600000.0) / 3600000.0) }
        else { (((target * 1000.0 - el_).max(0.0) / 1000.0).ceil(), (1.0 - el_ / (target * 1000.0)).max(0.0)) };
    if let Some(p) = by_id("ring").parent_element() { set_style(&p, "--frac", &to_fixed(frac, 4)); }   // on the .timer box, where the progress line reads it
    let txt = fmt_clock(sec);
    // This runs 4 times a second, so only touch the page when something actually changed.
    let clock = by_id("clock");
    if text_of(&clock) != txt {
        // Each colon gets its own span, so looks with very large numerals can lift it to the middle of the figures.
        clear(&clock);
        for (i, part) in txt.split(':').enumerate() {
            if i > 0 { let c = el("span"); c.set_class_name("colon"); set_text(&c, ":"); let _ = clock.append_child(&c); }
            // Each digit gets its own span too, so a look can set it in a fixed-width slot and keep its own (unslashed) zero.
            for ch in part.chars() { let d = el("span"); d.set_class_name("d"); set_text(&d, &ch.to_string()); let _ = clock.append_child(&d); }
        }
        let _ = clock.set_attribute("data-len", &txt.chars().count().to_string());   // looks with very large numerals size hours down
    }
    let g = by_id("tiles");
    let tiles = kids(&g);
    let lit = (frac * TILES as f64).ceil() as usize;
    let key = format!("{}:{}", lit, tiles.len());
    if lm(|l| l.tiles_lit != key) {
        lm(|l| l.tiles_lit = key);
        for (i, t) in tiles.iter().enumerate() { let _ = t.set_attribute("class", if i < lit { if i + 1 == lit { "on hi" } else { "on" } } else { "" }); }
    }
    let title = if is_run { format!("{txt} · Orbit") } else { "Orbit".into() };
    if doc().title() != title { doc().set_title(&title); }
    let no_save = is_focus() && el_ < 1000.0;   // enable Finish and save once 1s has passed, without a pause
    let b = by_id("b-save");
    if disabled(&b) != no_save { set_disabled(&b, no_save); }
    if opt_id("now").is_some() { side::render_now(&txt, frac); }
}

/* ---------- selects ---------- */
pub fn fill_select(sel: &web_sys::HtmlSelectElement, items: Vec<(String, String)>, value: &str, blank: Option<&str>) {
    clear(sel);
    if let Some(b) = blank { let _ = sel.append_child(&opt("", b)); }
    for (v, l) in items { let _ = sel.append_child(&opt(&v, &l)); }
    sel.set_value(value);
    if sel.value() != value { sel.set_selected_index(0); }
}
pub fn subject_label(s: &Subject) -> String { if s.board.is_empty() { s.name.clone() } else { format!("{} · {}", s.name, s.board) } }
pub fn subject_colour(s: Option<&Subject>) -> String { match s { Some(s) => format!("var(--subj-{})", ns(s.c % 6.0 + 1.0)), None => "var(--text-3)".into() } }
pub fn fill_selects() {
    sm(|s| {
        if s.subject(s.u("subjectId")).is_none() { let v = s.subjects.first().map(|x| x.id.clone()).unwrap_or_default(); s.ui.set("subjectId", &v); }
        if s.activity(s.u("activityId")).is_none() { let v = s.activities.first().map(|x| x.id.clone()).unwrap_or_default(); s.ui.set("activityId", &v); }
    });
    let s = st();
    let no_subj = if s.subjects.is_empty() { Some("No subjects. Add one in Settings") } else { None };
    let no_act = if s.activities.is_empty() { Some("No activities. Add one in Settings") } else { None };
    let subs: Vec<(String, String)> = s.subjects.iter().map(|x| (x.id.clone(), subject_label(x))).collect();
    let acts: Vec<(String, String)> = s.activities.iter().map(|x| (x.id.clone(), x.name.clone())).collect();
    fill_select(&sel("t-subject"), subs.clone(), s.u("subjectId"), no_subj);
    fill_select(&sel("t-activity"), acts.clone(), s.u("activityId"), no_act);
    fill_select(&sel("m-subject"), subs.clone(), s.u("subjectId"), no_subj);
    fill_select(&sel("m-activity"), acts, s.u("activityId"), no_act);
    let prev = sel("task-subject").value();
    let keep = if s.subject(&prev).is_some() { prev } else { String::new() };
    fill_select(&sel("task-subject"), subs, &keep, Some("No subject"));
}

/* ---------- render: study ---------- */
pub fn render_timer() {
    let prog = has_progress();
    let focus = is_focus();
    let el_ = elapsed();
    let s = st();
    let t = &s.timer;
    if let Some(nx) = opt_id("nx-start") { set_disabled(&nx, t.running); set_text(&nx, if t.running { "Timer running" } else { "Start focusing" }); }
    for m in ["pomodoro", "timer", "stopwatch"] {
        let b = by_id(&format!("mode-{m}"));
        pressed(&b, t.mode == m);
        let d = prog && t.mode != m;
        set_disabled(&b, d);
        set_title(&b, if d { "Finish or reset the current session first" } else { "" });
    }
    let brk = t.mode == "pomodoro" && t.phase != "focus";
    let ring = by_id("ring");
    let intro = ring.class_list().contains("intro");
    let _ = ring.set_attribute("class", &format!("ring{}{}", if brk { " is-break" } else { "" }, if intro { " intro" } else { "" }));
    let every = s.n("every");
    set_text(&by_id("phase"), &match (t.mode.as_str(), t.phase.as_str()) {
        ("stopwatch", _) => "Stopwatch".into(), ("timer", _) => "Timer".into(),
        (_, "focus") => format!("Focus, round {} of {}", ns(t.cycle % every + 1.0), ns(every)), (_, "short") => "Short break".into(), _ => "Long break".into(),
    });
    let dots = by_id("dots");
    clear(&dots);
    if t.mode == "pomodoro" {
        let filled = if t.phase == "long" { every } else { t.cycle % every };
        for i in 0..every as i64 { let _ = dots.append_child(&el("i").c(if (i as f64) < filled { "on" } else { "" })); }
    }
    hide(&by_id("cfg-timer"), t.mode != "timer");
    let tm = inp("t-minutes");
    tm.set_value(&ns(s.n("timerMinutes")));
    tm.set_disabled(prog);
    let cp = by_id("cfg-pomo");
    hide(&cp, t.mode != "pomodoro");
    set_text(&cp, &format!("{} min focus, {} min break, {} min long break after {} rounds.", ns(s.n("focus")), ns(s.n("short")), ns(s.n("long")), ns(every)));
    set_text(&by_id("b-start"), if t.running { "Pause" } else if prog { "Resume" } else { "Start" });
    if let Some(tb) = by_id("ring").parent_element() { let _ = tb.set_attribute("data-run", if t.running { "1" } else { "0" }); }   // looks can show a running session on the timer box
    set_text(&by_id("b-save"), if focus { "Finish and save" } else { "Skip break" });
    set_disabled(&by_id("b-save"), focus && el_ < 1000.0);
    set_disabled(&by_id("b-reset"), !prog);
    sel("t-subject").set_value(s.u("subjectId"));
    sel("t-activity").set_value(s.u("activityId"));
}

pub fn session_day(x: &Session) -> String { iso_day(&x.at) }
pub fn streaks() -> (i64, i64, bool) {
    let s = st();
    let mut tot: HashMap<String, f64> = HashMap::new();
    for x in &s.sessions { *tot.entry(session_day(x)).or_insert(0.0) += x.seconds; }
    let ok = |k: &str| tot.get(k).copied().unwrap_or(0.0) >= STREAK_MIN;
    let today = today_key();
    let mut cur = 0;
    let mut d = now();
    if !ok(&today) { d = add_days(&d, -1); }
    while ok(&dkey(&d)) { cur += 1; d = add_days(&d, -1); }
    let mut days: Vec<&String> = tot.keys().filter(|k| ok(k)).collect();
    days.sort();
    let (mut best, mut run, mut prev): (i64, i64, Option<&String>) = (0, 0, None);
    for k in days {
        run = if prev.map(|p| dkey(&add_days(&parse_key(p), 1)) == *k).unwrap_or(false) { run + 1 } else { 1 };
        if run > best { best = run; }
        prev = Some(k);
    }
    (cur, best, ok(&today))
}
pub fn render_streak() {
    let (n, best, done) = streaks();
    let mins = jround(STREAK_MIN / 60.0);
    set_text(&by_id("streak-big"), &format!("{}{}", n, if n == 1 { " day" } else { " days" }));
    let lead = if done { "Today counts. ".to_string() } else if n > 0 { format!("Study {} minutes today to keep it going. ", ns(mins)) } else { format!("Study {} minutes to start one. ", ns(mins)) };
    set_text(&by_id("streak-note"), &format!("{}Best: {}{}.", lead, best.max(n), if best == 1 { " day" } else { " days" }));
}
pub fn render_today() {
    if opt_id("wmap").is_some() { side::render_side(); }
    render_streak();
    let today = today_key();
    {
        let s = st();
        let mut list: Vec<&Session> = s.sessions.iter().filter(|x| session_day(x) == today).collect();
        set_text(&by_id("today-big"), &fmt_dur(list.iter().map(|x| x.seconds).sum()));
        set_text(&by_id("today-date"), &ldate(&now(), &[("weekday", "long"), ("day", "numeric"), ("month", "long")]));
        let ul = by_id("today-list");
        clear(&ul);
        if list.is_empty() { let _ = ul.append_child(&el("li").c("empty").t("No sessions yet today.")); }
        list.sort_by(|a, b| b.at.cmp(&a.at));
        for x in list.iter().take(5) {
            let sj = s.subject(&x.subject_id);
            let ac = s.activity(&x.activity_id);
            let w = js_sys::Date::new(&x.at.as_str().into());
            let _ = ul.append_child(&el("li").c("row")
                .k(&el("i").c("sdot").s(&format!("--c:{}", subject_colour(sj))))
                .k(&el("span").c("grow").x(sj.map(|v| v.name.as_str()).unwrap_or("Removed subject"))
                    .k(&el("span").c("sec").t(&format!("{} · {}", ac.map(|v| v.name.as_str()).unwrap_or("Removed activity"), hm(&w)))))
                .k(&el("span").c("val").t(&fmt_dur(x.seconds))));
        }
    }
    let due = topics::due_count();
    hide(&by_id("due-callout"), due == 0);
    if due > 0 { set_text(&by_id("due-text"), &format!("{}{} due for revision.", due, if due == 1 { " topic is" } else { " topics are" })); }
}

pub fn build_ring() {
    let g = by_id("tiles");
    let ns_ = "http://www.w3.org/2000/svg";
    for i in 0..TILES {
        let a = i as f64 / TILES as f64 * std::f64::consts::PI * 2.0 - std::f64::consts::PI / 2.0;
        let r = doc().create_element_ns(Some(ns_), "rect").unwrap();
        for (k, v) in [("x", "-6"), ("y", "-6"), ("width", "12"), ("height", "12")] { let _ = r.set_attribute(k, v); }
        let _ = r.set_attribute("transform", &format!("translate({} {}) rotate({})", to_fixed(150.0 + a.cos() * 132.0, 1), to_fixed(150.0 + a.sin() * 132.0, 1), to_fixed(a * 180.0 / std::f64::consts::PI, 1)));
        let _ = g.append_child(&r);
    }
}

pub fn bind() {
    for m in ["pomodoro", "timer", "stopwatch"] { on_id(&format!("mode-{m}"), "click", move |_| set_mode(m)); }
    on_id("b-start", "click", |_| if running() { pause() } else { start() });
    on_id("b-save", "click", |_| finish_and_save());
    on_id("b-reset", "click", |_| reset_clicked());
    on_id("t-subject", "change", |_| { let v = sel("t-subject").value(); sm(|s| s.ui.set("subjectId", &v)); persist(); });
    on_id("t-activity", "change", |_| { let v = sel("t-activity").value(); sm(|s| s.ui.set("activityId", &v)); persist(); });
    on_id("t-minutes", "change", |_| {
        let i = inp("t-minutes");
        let cur = st().n("timerMinutes");
        let n = num_str(&i.value());
        let v = jround(if n == 0.0 || n.is_nan() { cur } else { n }).max(1.0).min(600.0);
        i.set_value(&ns(v));
        let prog = has_progress();
        sm(|s| { s.settings.set("timerMinutes", v); if s.timer.mode == "timer" && !prog { s.timer.target_sec = target_for("timer", "focus", &s.settings); } });
        persist(); update_clock();
    });
    for m in [15.0, 30.0, 45.0, 60.0] {
        let b = el("button").a("type", "button").c("btn").t(&format!("{} min", ns(m))).on("click", move |_| {
            if has_progress() { return; }
            inp("t-minutes").set_value(&ns(m));
            sm(|s| { s.settings.set("timerMinutes", m); s.timer.target_sec = target_for("timer", "focus", &s.settings); });
            persist(); update_clock();
        });
        let _ = by_id("presets").append_child(&b);
    }
}
