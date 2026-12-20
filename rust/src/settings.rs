// Settings: subjects and boards, activities, timer lengths, backup and restore, and the first-run setup guide.
use crate::prelude::*;
use wasm_bindgen_futures::{spawn_local, JsFuture};

pub fn board_select(value: &str, label: &str) -> web_sys::HtmlSelectElement {
    let s: web_sys::HtmlSelectElement = into(el("select").a("aria-label", label));
    for b in BOARDS { let _ = s.append_child(&opt(b, if b.is_empty() { "No exam board" } else { b })); }
    s.set_value(value);
    s
}
pub fn after_list_change() { study::fill_selects(); shell::render_all(); render_settings(); }
fn subject_list<'a>(s: &'a mut State, _: &str) -> Option<&'a mut Vec<Subject>> { Some(&mut s.subjects) }
fn activity_list<'a>(s: &'a mut State, _: &str) -> Option<&'a mut Vec<Activity>> { Some(&mut s.activities) }

pub fn render_settings() {
    let s = st();
    let sl = by_id("sub-list");
    clear(&sl);
    if s.subjects.is_empty() { let _ = sl.append_child(&el("p").c("empty").t("No subjects yet.")); }
    for x in &s.subjects {
        let name = input(el("input").a("type", "text").a("maxlength", "60").a("aria-label", "Subject name").a("value", &x.name));
        {
            let (n2, id, old) = (name.clone(), x.id.clone(), x.name.clone());
            on(&name, "change", move |_| {
                let v = n2.value().trim().to_string();
                if v.is_empty() { n2.set_value(&old); return; }
                sm(|s| {
                    let Some(x) = s.subjects.iter_mut().find(|x| x.id == id) else { return };
                    let was = std::mem::replace(&mut x.name, v.clone());
                    for m in s.modules.iter_mut().filter(|m| m.subject == was && topics::is_own(m)) { m.subject = v.clone(); }   // its custom lists follow the new name
                });
                persist(); study::fill_selects(); shell::render_all();
            });
        }
        let board = board_select(&x.board, &format!("Exam board for {}", x.name));
        {
            let (b2, id) = (board.clone(), x.id.clone());
            on(&board, "change", move |_| { let v = b2.value(); sm(|s| if let Some(x) = s.subjects.iter_mut().find(|x| x.id == id) { x.board = v; }); persist(); study::fill_selects(); shell::render_all(); });
        }
        let (id, msg) = (x.id.clone(), format!("{} removed.", x.name));
        let del = el("button").a("type", "button").c("x").a("title", "Remove subject").a("aria-label", &format!("Remove {}", x.name)).t("×")
            .on("click", move |_| remove_with_undo(subject_list, "", &id, &msg, after_list_change));
        let _ = sl.append_child(&el("div").c("row sub-row").k(&el("i").c("sdot").s(&format!("--c:{}", subject_colour(Some(x))))).k(&name).k(&board).k(&del));
    }
    let al = by_id("act-list");
    clear(&al);
    for a in &s.activities {
        let (id, msg) = (a.id.clone(), format!("{} removed.", a.name));
        let del = el("button").a("type", "button").c("x").a("title", "Remove activity").a("aria-label", &format!("Remove {}", a.name)).t("×")
            .on("click", move |_| remove_with_undo(activity_list, "", &id, &msg, after_list_change));
        let _ = al.append_child(&el("span").c("act").k(&el("span").t(&a.name)).k(&del));
    }
    for (id, k) in [("p-focus", "focus"), ("p-short", "short"), ("p-long", "long"), ("p-every", "every"), ("p-stale", "staleDays"), ("p-goal", "goalMinutes")] { inp(id).set_value(&ns(s.n(k))); }
    for b in kids(&by_id("theme-seg")) { pressed(&b, attr(&b, "data-th") == s.u("theme")); }
    for b in kids(&by_id("look-seg")) { pressed(&b, attr(&b, "data-lk") == s.u("look")); }
    sel("critter-pick").set_value(s.u("animals"));
    for b in kids(&by_id("pal-seg")) { pressed(&b, attr(&b, "data-pal") == s.u("palette")); }
    inp("topics-on").set_checked(topics::gcse(&s));
    inp("own-topics-on").set_checked(topics::custom(&s));
    inp("uni-topics-on").set_checked(topics::uni(&s));
}

pub fn data_json(pretty: bool) -> String {
    let s = st();
    if pretty { serde_json::to_string_pretty(&s.data()).unwrap() } else { serde_json::to_string(&s.data()).unwrap() }
}

pub fn bind() {
    let sb = by_id("sub-board");
    clear(&sb);
    for b in BOARDS { let _ = sb.append_child(&opt(b, if b.is_empty() { "No exam board" } else { b })); }
    on_id("sub-form", "submit", |e| {
        e.prevent_default();
        let n = inp("sub-name").value().trim().to_string();
        if n.is_empty() { return; }
        let board = sel("sub-board").value();
        sm(|s| { let c = s.n("colourSeq"); s.subjects.push(Subject { id: uid(), name: n, c: c % 6.0, board, extra: Extra::new() }); s.settings.set("colourSeq", c + 1.0); });
        inp("sub-name").set_value("");
        persist(); after_list_change();
    });
    on_id("act-form", "submit", |e| {
        e.prevent_default();
        let n = inp("act-name").value().trim().to_string();
        if n.is_empty() { return; }
        sm(|s| s.activities.push(Activity { id: uid(), name: n, extra: Extra::new() }));
        inp("act-name").set_value("");
        persist(); after_list_change();
    });
    for (id, k, lo, hi) in [("p-focus", "focus", 1.0, 180.0), ("p-short", "short", 1.0, 60.0), ("p-long", "long", 1.0, 120.0), ("p-every", "every", 2.0, 12.0), ("p-stale", "staleDays", 1.0, 90.0), ("p-goal", "goalMinutes", 5.0, 600.0)] {
        on_id(id, "change", move |_| {
            let i = inp(id);
            let n = num_str(&i.value());
            let cur = st().n(k);
            let v = jround(if n == 0.0 || n.is_nan() { cur } else { n }).max(lo).min(hi);
            i.set_value(&ns(v));
            let prog = study::has_progress();
            sm(|s| { s.settings.set(k, v); if s.timer.mode == "pomodoro" && !prog { s.timer.target_sec = target_for("pomodoro", &s.timer.phase.clone(), &s.settings); } });
            persist(); study::render_timer(); study::update_clock(); topics::render_topics(); study::render_today();
        });
    }

    /* backup */
    on_id("export", "click", |_| {
        if download(&format!("study-log-backup-{}.json", today_key()), "application/json", &data_json(true)) { toast("Backup downloaded."); }
        else { toast("This browser could not create the backup file."); }
    });
    on_id("import-file", "change", |_| {
        let i = inp("import-file");
        let Some(f) = i.files().and_then(|l| l.get(0)) else { return };
        spawn_local(async move {
            let txt = JsFuture::from(f.text()).await.ok().and_then(|v| v.as_string()).unwrap_or_default();
            let parsed = serde_json::from_str::<serde_json::Value>(&txt).ok();
            let res = parsed.as_ref().and_then(|d| { let s = st(); import(&s, d).ok() });
            match res {
                Some((new, n_sessions, n_tasks)) => {
                    sm(|s| *s = new);
                    persist(); study::fill_selects(); shell::render_all(); render_settings();
                    toast(&format!("Backup restored: {n_sessions} sessions and {n_tasks} tasks."));
                }
                None => toast("That file is not an Orbit backup."),
            }
            inp("import-file").set_value("");
        });
    });
    for (id, k) in [("topics-on", "topicList"), ("own-topics-on", "ownTopics"), ("uni-topics-on", "uniTopics")] {
        on_id(id, "change", move |_| {
            let v = inp(id).checked();
            sm(|s| { s.settings.set(k, if v { 1.0 } else { 0.0 }); if v && k == "uniTopics" { add_uni(s); } });
            persist(); after_list_change();
        });
    }
    bind_setup();
}

/* ---------- first-run setup guide (optional; Settings > Run setup again) ---------- */
#[derive(Clone)]
struct Row { name: String, subj: Option<String>, on: bool, board: String }
struct Setup { step: usize, rows: Vec<Row>, auto: bool, goal: String, topics: bool, own: bool, uni: bool }
static SETUP: G<Setup> = G::new();
fn su<R>(f: impl FnOnce(&mut Setup) -> R) -> R { f(&mut SETUP.get_mut()) }

fn find_subject(s: &State, name: &str) -> Option<Subject> { let n = name.to_lowercase(); s.subjects.iter().find(|x| x.name.to_lowercase() == n).cloned() }
fn has_data(s: &State, id: &str) -> bool { s.sessions.iter().any(|x| x.subject_id == id) || s.grades.iter().any(|x| x.subject_id == id) || s.tasks.iter().any(|x| x.subject_id == id) }
/// Every default subject, then any custom ones already on the list.
fn setup_rows() -> Vec<Row> {
    let s = st();
    let mut rows = vec![];
    let mut seen = std::collections::HashSet::new();
    for d in defaults().subjects {
        let x = find_subject(&s, &d.name);
        seen.insert(d.name.to_lowercase());
        rows.push(Row { name: d.name.clone(), on: x.is_some(), board: x.as_ref().map(|x| x.board.clone()).unwrap_or(d.board.clone()), subj: x.map(|x| x.id) });
    }
    for x in &s.subjects {
        if !seen.insert(x.name.to_lowercase()) { continue; }
        rows.push(Row { name: x.name.clone(), subj: Some(x.id.clone()), on: true, board: x.board.clone() });
    }
    rows
}
fn setup_msg(msg: &str) { if let Some(m) = opt_id("setup-msg") { set_text(&m, msg); } }
fn subjects_step(body: &web_sys::Element) {
    let _ = body.append_child(&el("p").c("note").t("Tick the subjects you take and pick each exam board. You can change this later in Settings."));
    // the GCSE topic list is optional, so only people who want it get the Topics tab
    let tb = el("div").c("block");
    let tc = input(el("input").a("type", "checkbox").a("id", "su-topics"));
    tc.set_checked(su(|x| x.topics));
    { let c2 = tc.clone(); on(&tc, "change", move |_| { let v = c2.checked(); su(|x| x.topics = v); }); }
    let _ = tb.append_child(&el("div").c("row setup-row opt").k(&tc).k(&el("label").a("for", "su-topics").t("GCSE topic list").k(&el("span").c("sec").t("Adds a Topics tab where you rate how well you know each topic in your exam specifications."))));
    let oc = input(el("input").a("type", "checkbox").a("id", "su-own-topics"));
    oc.set_checked(su(|x| x.own));
    { let c2 = oc.clone(); on(&oc, "change", move |_| { let v = c2.checked(); su(|x| x.own = v); }); }
    let _ = tb.append_child(&el("div").c("row setup-row opt").k(&oc).k(&el("label").a("for", "su-own-topics").t("Custom topic lists").k(&el("span").c("sec").t("Build your own lists of sections and topics for any subject, also in the Topics tab."))));
    let uc = input(el("input").a("type", "checkbox").a("id", "su-uni-topics"));
    uc.set_checked(su(|x| x.uni));
    { let c2 = uc.clone(); on(&uc, "change", move |_| { let v = c2.checked(); su(|x| x.uni = v); }); }
    let _ = tb.append_child(&el("div").c("row setup-row opt").k(&uc).k(&el("label").a("for", "su-uni-topics").t("University topic list").k(&el("span").c("sec").t("Year 1 biology: Genetics, Animals and Biochemistry. Adds these subjects with their module topics."))));
    let _ = body.append_child(&tb);
    let block = el("div").c("block");
    let rows = su(|x| x.rows.clone());
    for (i, r) in rows.iter().enumerate() {
        let id = format!("su-{i}");
        let cb = input(el("input").a("type", "checkbox").a("id", &id));
        cb.set_checked(r.on);
        let note = el("span").c("sec").t("Has your data");
        let subj = r.subj.clone();
        let show_note = { let note = note.clone(); move |on: bool| { let hd = subj.as_deref().map(|id| has_data(&st(), id)).unwrap_or(false); hide(&note, on || !hd); } };
        show_note(r.on);
        { let c2 = cb.clone(); on(&cb, "change", move |_| { let v = c2.checked(); su(|x| x.rows[i].on = v); show_note(v); }); }
        let sl = board_select(&r.board, &format!("Exam board for {}", r.name));
        { let s2 = sl.clone(); on(&sl, "change", move |_| { let v = s2.value(); su(|x| x.rows[i].board = v); }); }
        let _ = block.append_child(&el("div").c("row setup-row").k(&cb).k(&el("label").a("for", &id).x(&r.name).k(&note)).k(&sl));
    }
    let _ = body.append_child(&block);
    let inp_new = input(el("input").a("type", "text").a("id", "setup-new").a("maxlength", "60").a("autocomplete", "off"));
    let i2 = inp_new.clone();
    let form = el("form").c("setup-add")
        .k(&el("div").c("field").k(&el("label").c("label").a("for", "setup-new").t("Add another subject")).k(&inp_new))
        .k(&el("button").a("type", "submit").c("btn").t("Add"))
        .on("submit", move |e| {
            e.prevent_default();
            let n = i2.value().split_whitespace().collect::<Vec<_>>().join(" ");
            if n.is_empty() { return; }
            if su(|x| x.rows.iter().any(|r| r.name.to_lowercase() == n.to_lowercase())) { setup_msg(&format!("{n} is already in the list.")); return; }
            let name: String = n.chars().take(60).collect();
            su(|x| x.rows.push(Row { name, subj: None, on: true, board: String::new() }));
            setup_msg(""); render_setup(false);
            if let Some(f) = opt_id("setup-new") { focus(&f); }
        });
    let _ = body.append_child(&form);
    let _ = body.append_child(&el("p").c("warn").a("id", "setup-msg").a("role", "status"));
}
fn targets_step(body: &web_sys::Element) {
    let _ = body.append_child(&el("p").c("note").t("Pick the grade you are aiming for in each subject, or leave it as No target. You can change these later in Grades."));
    let s = st();
    if s.subjects.is_empty() { let _ = body.append_child(&el("p").c("empty").t("No subjects yet. Go back and tick some.")); return; }
    let block = el("div").c("block");
    for (i, x) in s.subjects.iter().enumerate() {
        let id = format!("st-{i}");
        let sl: web_sys::HtmlSelectElement = into(el("select").a("id", &id).a("data-sid", &x.id));
        let cur = s.targets.get(&x.id).copied().unwrap_or(0);
        let mut opts = vec![9, 8, 7, 6, 5, 4, 3];
        if (1..3).contains(&cur) { opts.push(cur); }
        let _ = sl.append_child(&opt("", "No target"));
        for g in opts { let _ = sl.append_child(&opt(&g.to_string(), &format!("Grade {g}"))); }
        sl.set_value(&if cur > 0 { cur.to_string() } else { String::new() });
        let _ = block.append_child(&el("div").c("row setup-row tgt").k(&el("label").a("for", &id).t(&subject_label(x))).k(&sl));
    }
    let _ = body.append_child(&block);
}
fn goal_step(body: &web_sys::Element) {
    let _ = body.append_child(&el("p").c("note").t("How many minutes a day do you want to study? Today shows how close you are. Pick anything from 5 to 600."));
    let i = input(el("input").a("type", "number").a("id", "setup-goal").a("min", "5").a("max", "600").a("step", "5").a("inputmode", "numeric"));
    let g = su(|x| x.goal.clone());
    i.set_value(&if g.is_empty() { ns(st().n("goalMinutes")) } else { g });
    { let i2 = i.clone(); on(&i, "input", move |_| { let v = i2.value(); su(|x| x.goal = v); }); }
    on(&i, "keydown", |e| { let k: web_sys::KeyboardEvent = e.unchecked_into(); if k.key() == "Enter" { k.prevent_default(); setup_next(); } });
    let _ = body.append_child(&el("div").c("field goal").k(&el("label").c("label").a("for", "setup-goal").t("Minutes per day")).k(&i));
}
const STEPS: [&str; 3] = ["Your subjects", "Target grades (optional)", "Daily study goal (optional)"];
fn render_setup(focus_heading: bool) {
    let step = su(|x| x.step);
    let body = by_id("setup-body");
    let keep = body.scroll_top();
    set_text(&by_id("setup-step"), &format!("Step {} of {}", step + 1, STEPS.len()));
    set_text(&by_id("setup-title"), STEPS[step]);
    clear(&body);
    match step { 0 => subjects_step(&body), 1 => targets_step(&body), _ => goal_step(&body) }
    body.set_scroll_top(keep);
    hide(&by_id("setup-back"), step == 0);
    set_text(&by_id("setup-next"), if step == STEPS.len() - 1 { "Finish" } else { "Next" });
    if focus_heading { body.set_scroll_top(0); focus(&by_id("setup-title")); }
}
pub fn open_setup(auto: bool) {
    let d = dlg("setup");
    if d.open() { return; }
    if auto && query("dialog[open]").is_some() { return; }
    let rows = setup_rows();
    let (topics, own, uni) = { let s = st(); (topics::gcse(&s), topics::custom(&s), topics::uni(&s)) };
    SETUP.put(Some(Setup { step: 0, rows, auto, goal: String::new(), topics, own, uni }));
    render_setup(false);
    let _ = d.show_modal();
    focus(&by_id("setup-title"));
}
fn close_setup() { let d = dlg("setup"); if d.open() { d.close(); } }
fn setup_skip() {
    sm(|s| s.settings.set("setupDone", 1.0));
    persist(); close_setup();
    toast("You can run setup again from Settings.");
}
fn apply_subjects() {
    let (rows, topics, own, uni) = su(|x| (x.rows.clone(), x.topics, x.own, x.uni));
    sm(|s| { s.settings.set("topicList", if topics { 1.0 } else { 0.0 }); s.settings.set("ownTopics", if own { 1.0 } else { 0.0 }); s.settings.set("uniTopics", if uni { 1.0 } else { 0.0 }); });
    sm(|s| for r in rows {
        match (&r.subj, r.on) {
            (None, true) => { let c = s.n("colourSeq"); s.subjects.push(Subject { id: uid(), name: r.name.clone(), c: c % 6.0, board: r.board.clone(), extra: Extra::new() }); s.settings.set("colourSeq", c + 1.0); }
            (Some(id), true) => if let Some(x) = s.subjects.iter_mut().find(|x| &x.id == id) { x.board = r.board.clone(); },
            (Some(id), false) => s.subjects.retain(|x| &x.id != id),
            (None, false) => {}
        }
    });
    if uni { sm(add_uni); }
    persist(); after_list_change();
    su(|x| x.step = 1);
    render_setup(true);
}
fn setup_next() {
    let step = su(|x| x.step);
    if step == 0 {
        let risky: Vec<String> = { let s = st(); su(|x| x.rows.iter().filter(|r| !r.on && r.subj.as_deref().map(|id| has_data(&s, id)).unwrap_or(false)).map(|r| r.name.clone()).collect()) };
        if !risky.is_empty() {
            confirm_sheet("Remove these subjects?", &format!("{}{} your data. Their sessions and grades stay saved but show as Removed subject.", risky.join(", "), if risky.len() == 1 { " has" } else { " have" }), "Remove", apply_subjects);
            return;
        }
        apply_subjects();
    } else if step == 1 {
        let picks: Vec<(String, String)> = query_all(&by_id("setup-body"), "select[data-sid]").into_iter().map(|e| { let v = e.unchecked_ref::<web_sys::HtmlSelectElement>().value(); (attr(&e, "data-sid"), v) }).collect();
        sm(|s| for (id, v) in picks { if v.is_empty() { s.targets.remove(&id); } else { s.targets.insert(id, num_str(&v) as i64); } });
        persist(); after_list_change();
        su(|x| x.step = 2);
        render_setup(true);
    } else {
        let n = num_str(&inp("setup-goal").value());
        let cur = st().n("goalMinutes");
        let v = jround(if n == 0.0 || n.is_nan() { cur } else { n }).max(5.0).min(600.0);
        sm(|s| { s.settings.set("goalMinutes", v); s.settings.set("setupDone", 1.0); });
        persist(); close_setup(); after_list_change();
        toast("All set.");
    }
}
fn bind_setup() {
    on_id("setup-next", "click", |_| setup_next());
    on_id("setup-back", "click", |_| { if su(|x| x.step) > 0 { su(|x| x.step -= 1); render_setup(true); } });
    on_id("setup-skip", "click", |_| setup_skip());
    on_id("setup", "cancel", |e| { e.prevent_default(); setup_skip(); });   // Esc counts as Skip setup, so it never nags
    on_id("setup-again", "click", |_| open_setup(false));
}
/// After the cloud replaced the lists: close a guide that was finished on another device, otherwise redraw it.
pub fn after_apply(cloud_done: bool) {
    if !dlg("setup").open() { return; }
    if su(|x| x.auto) && cloud_done { close_setup(); }
    else { let rows = setup_rows(); su(|x| x.rows = rows); render_setup(false); }
}
