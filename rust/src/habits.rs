// Orbit: habits, a week grid per habit, and a five-week constellation.
use crate::prelude::*;

fn is_sched(h: &Habit, d: &js_sys::Date) -> bool { h.days.contains(&(day_idx(d) as i64)) }
fn toggle_habit(id: &str, key: &str) {
    sm(|s| if let Some(h) = s.habits.iter_mut().find(|h| h.id == id) {
        match h.done.iter().position(|k| k == key) { Some(i) => { h.done.remove(i); } None => h.done.push(key.to_string()) }
    });
    persist(); render_orbit();
}
fn habit_list<'a>(s: &'a mut State, _: &str) -> Option<&'a mut Vec<Habit>> { Some(&mut s.habits) }

pub fn render_orbit() {
    let dsel = by_id("habit-days");
    clear(&dsel);
    let nhd = lm(|l| l.new_habit_days.clone());
    for (i, n) in DAY_NAMES.iter().enumerate() {
        let i = i as i64;
        let _ = dsel.append_child(&el("button").a("type", "button").t(n).a("aria-pressed", if nhd.contains(&i) { "true" } else { "false" }).on("click", move |_| {
            lm(|l| match l.new_habit_days.iter().position(|d| *d == i) { Some(at) => { if l.new_habit_days.len() > 1 { l.new_habit_days.remove(at); } } None => l.new_habit_days.push(i) });
            render_orbit();
        }));
    }
    let s = st();
    let (nw, today) = (now(), today_key());
    let ws = monday_of(&nw);
    let tl = by_id("habit-today");
    clear(&tl);
    let todays: Vec<&Habit> = s.habits.iter().filter(|h| is_sched(h, &nw)).collect();
    if s.habits.is_empty() { let _ = tl.append_child(&el("li").c("empty").t("No habits yet. Add the first one above.")); }
    else if todays.is_empty() { let _ = tl.append_child(&el("li").c("empty").t("Nothing scheduled today.")); }
    for h in todays {
        let done = h.done.contains(&today);
        let bx = input(el("input").a("type", "checkbox").a("id", &format!("habit-{}", h.id)));
        bx.set_checked(done);
        let (id, k) = (h.id.clone(), today.clone());
        on(&bx, "change", move |_| toggle_habit(&id, &k));
        let _ = tl.append_child(&el("li").c(if done { "row task done" } else { "row task" }).k(&el("label").k(&bx).k(&el("span").c("t").t(&h.name))));
    }

    let cards = by_id("habit-cards");
    clear(&cards);
    for h in &s.habits {
        let week = el("div").c("orbit-week");
        let (mut sched, mut did) = (0, 0);
        for i in 0..7 {
            let d = add_days(&ws, i);
            let k = dkey(&d);
            let on_ = is_sched(h, &d);
            let future = k > today;
            let ticked = h.done.contains(&k);
            if on_ && !future { sched += 1; if ticked { did += 1; } }
            let (id, kk) = (h.id.clone(), k.clone());
            let t = el("button").a("type", "button").c(&format!("wtile {}{}{}", if ticked { "l4" } else { "l0" }, if on_ { "" } else { " off" }, if k == today { " today" } else { "" }))
                .a("aria-pressed", if ticked { "true" } else { "false" })
                .a("aria-label", &format!("{}, {}{}", h.name, DAY_NAMES[i as usize], if ticked { ", done" } else if on_ { ", not done" } else { ", not scheduled" })).a("title", DAY_NAMES[i as usize])
                .on("click", move |_| toggle_habit(&id, &kk));
            set_disabled(&t, future);
            let _ = week.append_child(&t);
        }
        let (mut s30, mut d30) = (0, 0);
        for j in 0..30 { let dd = add_days(&nw, -j); if is_sched(h, &dd) { s30 += 1; if h.done.contains(&dkey(&dd)) { d30 += 1; } } }
        let id = h.id.clone();
        let x = el("button").a("type", "button").c("x").a("title", "Delete").a("aria-label", &format!("Delete {}", h.name)).t("×")
            .on("click", move |_| remove_with_undo(habit_list, "", &id, "Habit deleted.", render_orbit));
        let mut days = h.days.clone();
        days.sort_by_key(|d| d.to_string());   // the old app sorted these as text
        let label = if h.days.len() == 7 { "Every day".to_string() } else { days.iter().filter_map(|d| DAY_NAMES.get(*d as usize)).cloned().collect::<Vec<_>>().join(", ") };
        let _ = cards.append_child(&el("div").c("block pad orbit-card")
            .k(&el("div").c("row-between").k(&el("strong").t(&h.name)).k(&x))
            .k(&week)
            .k(&el("span").c("label").t(&label))
            .k(&el("span").c("note").t(&format!("This week: {} of {} so far. Last 30 days: {}.", did, sched, if s30 > 0 { format!("{}%", ns(jround(d30 as f64 / s30 as f64 * 100.0))) } else { "none scheduled".into() }))));
    }

    hide(&by_id("habit-sky-box"), s.habits.is_empty());
    let sky = by_id("habit-sky");
    clear(&sky);
    let start = add_days(&ws, -28);
    for n in 0..35 {
        let day = add_days(&start, n);
        let key = dkey(&day);
        let future = key > today;
        let (mut sc, mut dn) = (0, 0);
        for h in &s.habits { if is_sched(h, &day) { sc += 1; if h.done.contains(&key) { dn += 1; } } }
        let lvl = if sc > 0 { (4.0 * dn as f64 / sc as f64).ceil() as i64 } else { 0 };
        let label = format!("{}{}", ldate(&day, &[("weekday", "long"), ("day", "numeric"), ("month", "long")]), if future { String::new() } else { format!(": {dn} of {sc} habits") });
        let _ = sky.append_child(&el("span").c(&format!("wtile l{}{}{}", lvl, if key == today { " today" } else { "" }, if future { " future" } else { "" })).a("role", "img").a("aria-label", &label).a("title", &key));
    }
}

pub fn bind() {
    on_id("habit-name", "input", |_| set_disabled(&by_id("habit-add"), inp("habit-name").value().trim().is_empty()));
    on_id("habit-form", "submit", |e| {
        e.prevent_default();
        let name = inp("habit-name").value().trim().to_string();
        if name.is_empty() { return; }
        let mut days = lm(|l| l.new_habit_days.clone());
        days.sort_by_key(|d| d.to_string());
        sm(|s| s.habits.push(Habit { id: uid(), name, days, done: vec![], extra: Extra::new() }));
        inp("habit-name").set_value("");
        set_disabled(&by_id("habit-add"), true);
        persist(); render_orbit();
    });
}
