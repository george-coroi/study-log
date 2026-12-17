// Stats: a week of daily bars, totals by subject and activity, the day's sessions, and adding a session by hand.
use crate::prelude::*;
use std::collections::HashMap;

struct Entry { name: String, sec: f64, colour: String }
fn row_bars(container: &web_sys::Element, entries: Vec<Entry>, empty: &str) {
    clear(container);
    if entries.is_empty() { let _ = container.append_child(&el("p").c("note").t(empty)); return; }
    let max = entries[0].sec;
    for e in entries {
        let i = fill_bar(el("i").s(&format!("width:{}%", ns(jround(e.sec / max * 100.0).max(3.0)))));
        let _ = container.append_child(&el("div").c("rowbar").s(&format!("--c:{}", e.colour))
            .k(&el("div").c("top-line").k(&el("span").c("name").t(&e.name)).k(&el("span").c("time").t(&fmt_dur(e.sec))))
            .k(&el("div").c("bar").k(&i)));
    }
}
fn to_list(m: Vec<(String, Entry)>) -> Vec<Entry> {
    let mut v: Vec<Entry> = m.into_iter().map(|x| x.1).collect();
    v.sort_by(|a, b| b.sec.partial_cmp(&a.sec).unwrap_or(std::cmp::Ordering::Equal));
    v
}
fn sessions_list<'a>(s: &'a mut State, _: &str) -> Option<&'a mut Vec<Session>> { Some(&mut s.sessions) }

pub fn render_stats() {
    let day = lm(|l| l.day.clone());
    let sel_d = parse_key(&day);
    let ws = monday_of(&sel_d);
    let today = today_key();
    let keys: Vec<String> = (0..7).map(|i| dkey(&add_days(&ws, i))).collect();
    let s = st();
    let mut in_week: HashMap<String, Vec<&Session>> = keys.iter().map(|k| (k.clone(), vec![])).collect();
    for x in &s.sessions { if let Some(v) = in_week.get_mut(&study::session_day(x)) { v.push(x); } }
    let totals: Vec<f64> = keys.iter().map(|k| in_week[k].iter().map(|x| x.seconds).sum()).collect();
    let week_total: f64 = totals.iter().sum();
    let max = totals.iter().cloned().fold(3600.0, f64::max);
    let o = [("day", "numeric"), ("month", "short")];
    set_text(&by_id("wk-range"), &format!("{} to {}", ldate(&ws, &o), ldate(&add_days(&ws, 6), &o)));
    set_disabled(&by_id("wk-next"), dkey(&add_days(&ws, 7)) > today);

    let bars = by_id("bars");
    clear(&bars);
    for (idx, k) in keys.iter().enumerate() {
        let tot = totals[idx];
        let pct = if tot > 0.0 { jround(tot / max * 100.0).max(3.0) } else { 0.0 };
        let d = parse_key(k);
        let kk = k.clone();
        let b = el("button").a("type", "button").c(if *k == today { "bar-col today" } else { "bar-col" }).a("aria-pressed", if *k == day { "true" } else { "false" })
            .a("aria-label", &format!("{} {}: {}", DAY_NAMES[idx], d.get_date(), if tot > 0.0 { fmt_dur(tot) } else { "no study".into() }))
            .k(&el("span").c("bar-val").t(&fmt_compact(tot)))
            .k(&el("span").c("bar-track").k(&fill_bar(el("i").c("bar-fill").s(&format!("height:{}%", ns(pct))))))
            .k(&el("span").c("bar-day").t(DAY_NAMES[idx]))
            .k(&el("span").c("bar-date").t(&d.get_date().to_string()))
            .on("click", move |_| { lm(|l| l.day = kk.clone()); render_stats(); });
        let _ = bars.append_child(&b);
    }

    let sel_sessions: Vec<&Session> = in_week.get(&day).cloned().unwrap_or_default();
    set_text(&by_id("s-day-label"), &if day == today { "Today".into() } else { ldate(&parse_key(&day), &[("weekday", "long")]) });
    set_text(&by_id("s-day"), &fmt_dur(sel_sessions.iter().map(|x| x.seconds).sum()));
    set_text(&by_id("s-week"), &fmt_dur(week_total));
    let elapsed_days = keys.iter().filter(|k| **k <= today).count();
    set_text(&by_id("s-avg"), &fmt_dur(if elapsed_days > 0 { jround(week_total / elapsed_days as f64) } else { 0.0 }));

    let mut subj: Vec<(String, Entry)> = vec![];
    let mut act: Vec<(String, Entry)> = vec![];
    let add = |list: &mut Vec<(String, Entry)>, name: String, sec: f64, colour: String| {
        match list.iter_mut().find(|x| x.0 == name) { Some(x) => x.1.sec += sec, None => list.push((name.clone(), Entry { name, sec, colour })) }
    };
    for k in &keys {
        for x in &in_week[k] {
            let sj = s.subject(&x.subject_id);
            let ac = s.activity(&x.activity_id);
            add(&mut subj, sj.map(subject_label).unwrap_or_else(|| "Removed subject".into()), x.seconds, subject_colour(sj));
            add(&mut act, ac.map(|a| a.name.clone()).unwrap_or_else(|| "Removed activity".into()), x.seconds, "var(--accent)".into());
        }
    }
    row_bars(&by_id("by-subject"), to_list(subj), "No study logged this week.");
    row_bars(&by_id("by-activity"), to_list(act), "No study logged this week.");

    set_text(&by_id("log-title"), &format!("Sessions on {}", ldate(&parse_key(&day), &[("weekday", "long"), ("day", "numeric"), ("month", "long")])));
    let sl = by_id("session-list");
    clear(&sl);
    if sel_sessions.is_empty() { let _ = sl.append_child(&el("li").c("empty").t("No sessions on this day.")); }
    let mut sorted = sel_sessions.clone();
    sorted.sort_by(|a, b| b.at.cmp(&a.at));
    for x in sorted {
        let sj = s.subject(&x.subject_id);
        let ac = s.activity(&x.activity_id);
        let when = js_sys::Date::new(&x.at.as_str().into());
        let id = x.id.clone();
        let del = el("button").a("type", "button").c("x").a("title", "Delete session").a("aria-label", "Delete session").t("×")
            .on("click", move |_| remove_with_undo(sessions_list, "", &id, "Session deleted.", shell::render_all));
        let _ = sl.append_child(&el("li").c("row")
            .k(&el("i").c("sdot").s(&format!("--c:{}", subject_colour(sj))))
            .k(&el("span").c("grow").x(sj.map(|v| v.name.as_str()).unwrap_or("Removed subject")).k(&el("span").c("sec").t(&format!("{} · {}", ac.map(|v| v.name.as_str()).unwrap_or("Removed activity"), hm(&when)))))
            .k(&el("span").c("val").t(&fmt_dur(x.seconds))).k(&del));
    }
    let md = inp("m-date");
    md.set_max(&today);
    if md.value().is_empty() { md.set_value(&day); }
}

fn shift_week(n: i32) {
    let today = today_key();
    lm(|l| { l.day = dkey(&add_days(&parse_key(&l.day), n * 7)); if l.day > today { l.day = today.clone(); } });
    inp("m-date").set_value("");
    render_stats();
}
pub fn bind() {
    on_id("wk-prev", "click", |_| shift_week(-1));
    on_id("wk-next", "click", |_| shift_week(1));
    on_id("wk-now", "click", |_| { lm(|l| l.day = today_key()); inp("m-date").set_value(""); render_stats(); });
    on_id("manual-form", "submit", |e| {
        e.prevent_default();
        let (sj, ac) = { let s = st(); (s.subject(&sel("m-subject").value()).cloned(), s.activity(&sel("m-activity").value()).cloned()) };
        let mins = jround(num_str(&inp("m-min").value()));
        let dv = inp("m-date").value();
        let miss = if sj.is_none() { "m-subject" } else { "m-activity" };
        let (Some(sj), Some(ac)) = (sj, ac) else { toast("Pick a subject and an activity for the session."); pulse(&by_id(miss), "nope"); return };
        if !(mins >= 1.0) || dv.is_empty() { toast("Enter a date and a number of minutes."); pulse(&by_id(if dv.is_empty() { "m-date" } else { "m-min" }), "nope"); return; }
        let d = parse_key(&dv);
        d.set_hours(12); d.set_minutes(0); d.set_seconds(0); d.set_milliseconds(0);
        let mut extra = Extra::new();
        extra.insert("mode".into(), "manual".into());
        let at: String = d.to_iso_string().into();
        sm(|s| s.sessions.push(Session { id: uid(), subject_id: sj.id.clone(), activity_id: ac.id.clone(), at, seconds: mins * 60.0, extra }));
        lm(|l| l.day = dv.clone());
        persist(); shell::render_all();
        toast(&format!("Added {} of {}.", fmt_dur(mins * 60.0), sj.name));
    });
}
