// Grades: one tab per subject, results as 9-tile columns, a target grade and the history.
use crate::prelude::*;

const GRADE_KINDS: [&str; 3] = ["Mock", "Past paper", "Test"];
pub fn grade_text(g: i64) -> String { if g == 0 { "U".into() } else { g.to_string() } }   // 0 is stored for U
fn grades_for(s: &State, id: &str) -> Vec<Grade> {
    let mut v: Vec<Grade> = s.grades.iter().filter(|g| g.subject_id == id).cloned().collect();
    v.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| if a.id < b.id { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater }));
    v
}
fn target_of(s: &State, id: &str) -> i64 { s.targets.get(id).copied().filter(|t| (1..=9).contains(t)).unwrap_or(0) }
struct Summary { n: usize, list: Vec<Grade>, latest: i64, delta: Option<i64>, avg: f64, best: i64 }
fn summary(s: &State, id: &str) -> Summary {
    let list = grades_for(s, id);
    let n = list.len();
    if n == 0 { return Summary { n, list, latest: 0, delta: None, avg: 0.0, best: 0 }; }
    let latest = list[n - 1].grade;
    let delta = if n > 1 { Some(latest - list[n - 2].grade) } else { None };
    let sum: i64 = list.iter().map(|x| x.grade).sum();
    let best = list.iter().map(|x| x.grade).max().unwrap_or(0).max(0);
    Summary { n, latest, delta, avg: sum as f64 / n as f64, best, list }
}
fn short_date(key: &str) -> String { ldate(&parse_key(key), &[("day", "numeric"), ("month", "short")]) }
fn grade_line(x: &Grade) -> String {
    let marks = match (x.marks, x.out_of) { (Some(m), Some(o)) if o != 0.0 => format!("{}/{} marks", ns(m), ns(o)), _ => String::new() };
    [x.kind.clone(), short_date(&x.date), marks].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" · ")
}
fn pick(id: String) { sm(|s| s.ui.set("gradeSubject", &id)); persist(); render_grades(); }
fn grade_list<'a>(s: &'a mut State, _: &str) -> Option<&'a mut Vec<Grade>> { Some(&mut s.grades) }

/// Progress shows one half at a time: study time (the week chart and the session log) or grades.
pub fn render_progress_switch() {
    let which = if st().u("progress") == "grades" { "grades" } else { "time" };
    for b in kids(&by_id("prog-seg")) { pressed(&b, attr(&b, "data-prog") == which); }
    hide(&by_id("prog-time"), which != "time");
    hide(&by_id("prog-grades"), which != "grades");
}
pub fn bind() {
    for b in kids(&by_id("prog-seg")) {
        let v = attr(&b, "data-prog");
        on(&b, "click", move |_| { sm(|s| s.ui.set("progress", &v)); persist(); render_progress_switch(); });
    }
}
pub fn render_grades() {
    render_progress_switch();
    let fix = { let s = st(); let cur = s.u("gradeSubject"); cur != "all" && s.subject(cur).is_none() };
    if fix { sm(|s| s.ui.set("gradeSubject", "all")); }   // that subject was removed
    let s = st();
    let cur = s.u("gradeSubject").to_string();
    let tabs = by_id("g-tabs");
    clear(&tabs);
    let tab = |id: &str, label: &str, colour: Option<String>| {
        let b = el("button").a("type", "button").c("tab").a("aria-pressed", if cur == id { "true" } else { "false" });
        let b = match colour { Some(c) => b.k(&el("i").c("sdot").s(&format!("--c:{c}"))).x(label), None => b.x(label) };
        let id = id.to_string();
        let _ = tabs.append_child(&b.on("click", move |_| pick(id.clone())));
    };
    tab("all", "Overview", None);
    for x in &s.subjects { tab(&x.id, &x.name, Some(subject_colour(Some(x)))); }
    let body = by_id("g-body");
    clear(&body);
    let subj = if cur != "all" { s.subject(&cur).cloned() } else { None };
    match subj { Some(sj) => render_subject(&s, &body, &sj), None => render_overview(&s, &body) }
}

fn render_overview(s: &State, body: &web_sys::Element) {
    let ul = el("ul");
    for x in &s.subjects {
        let m = summary(s, &x.id);
        let t = target_of(s, &x.id);
        let mut parts = vec![if m.n > 0 { format!("{}{}", m.n, if m.n == 1 { " result" } else { " results" }) } else { "No results yet".into() }];
        if t > 0 { parts.push(format!("target {t}")); }
        if m.n > 0 && t > 0 { parts.push(if m.latest >= t { "on target".into() } else { format!("{} below", t - m.latest) }); }
        let spark = el("span").c("g-spark").s(&format!("--c:{}", subject_colour(Some(x)))).a("aria-hidden", "true");
        for g in m.list.iter().skip(m.n.saturating_sub(6)) { let _ = spark.append_child(&el("i").s(&format!("--h:{}%", ns(g.grade as f64 / 9.0 * 100.0)))); }
        let id = x.id.clone();
        let open = el("button").a("type", "button").a("aria-label", &format!("{}: open grades", x.name))
            .k(&el("i").c("sdot").s(&format!("--c:{}", subject_colour(Some(x)))))
            .k(&el("span").c("grow").x(&subject_label(x)).k(&el("span").c("sec").t(&parts.join(" · "))))
            .k(&spark).k(&el("span").c("g-big").t(&if m.n > 0 { grade_text(m.latest) } else { "–".into() }))
            .on("click", move |_| pick(id.clone()));
        let _ = ul.append_child(&el("li").c("row g-row").k(&open));
    }
    let _ = body.append_child(&el("div").c("block").k(&ul));
    if s.grades.is_empty() { let _ = body.append_child(&el("p").c("note").s("margin-top:var(--s-3)").t("Open a subject tab and add your first mock, past paper or test result.")); }
}

fn field(label: &str, input: &web_sys::Element) -> web_sys::Element {
    el("div").c("field").k(&el("label").c("label").a("for", &input.id()).t(label)).k(input)
}
fn render_subject(s: &State, body: &web_sys::Element, sj: &Subject) {
    let m = summary(s, &sj.id);
    let t = target_of(s, &sj.id);
    let colour = subject_colour(Some(sj));

    /* summary and target */
    let sel_t: web_sys::HtmlSelectElement = into(el("select").a("id", "g-target").a("aria-label", "Target grade").k(&opt("", "No target")));
    for g in [9, 8, 7, 6, 5, 4, 3] { let _ = sel_t.append_child(&opt(&g.to_string(), &format!("Grade {g}"))); }
    sel_t.set_value(&if t > 0 { t.to_string() } else { String::new() });
    {
        let (sl, id) = (sel_t.clone(), sj.id.clone());
        on(&sel_t, "change", move |_| {
            let v = sl.value();
            sm(|s| if v.is_empty() { s.targets.remove(&id); } else { s.targets.insert(id.clone(), num_str(&v) as i64); });
            persist(); render_grades();
        });
    }
    let latest_note = if m.n == 0 { String::new() } else { match m.delta { None => "first result".into(), Some(d) if d > 0 => format!("+{d} since last"), Some(d) if d < 0 => format!("{d} since last"), _ => "same as last".into() } };
    let tgt_label = if t > 0 && m.n > 0 { if m.latest >= t { "Latest is on target".to_string() } else { let g = t - m.latest; format!("{} grade{} to go", g, if g == 1 { "" } else { "s" }) } } else { "Target grade".into() };
    let _ = body.append_child(&el("div").c("block pad").k(&el("div").c("trio").s("margin-top:0")
        .k(&el("div").k(&el("span").c("stat-sm").t(&if m.n > 0 { grade_text(m.latest) } else { "–".into() })).k(&el("span").c("label").t(&if latest_note.is_empty() { "Latest".into() } else { format!("Latest · {latest_note}") })))
        .k(&el("div").k(&el("span").c("stat-sm").t(&if m.n > 0 { to_fixed(m.avg, 1) } else { "–".into() })).k(&el("span").c("label").t(&if m.n > 0 { format!("Average · best {}", grade_text(m.best)) } else { "Average".into() })))
        .k(&el("div").k(&sel_t).k(&el("span").c("label").t(&tgt_label)))));

    /* add or edit a result */
    let edit_id = lm(|l| l.grade_edit.clone());
    let editing = edit_id.and_then(|id| s.grades.iter().find(|x| x.id == id && x.subject_id == sj.id).cloned());
    if editing.is_none() { lm(|l| l.grade_edit = None); }
    let mut kinds: Vec<String> = GRADE_KINDS.iter().map(|k| k.to_string()).collect();
    for x in &s.grades { if !x.kind.is_empty() && !kinds.contains(&x.kind) { kinds.push(x.kind.clone()); } }
    let kind = input(el("input").a("type", "text").a("id", "g-kind").a("list", "g-kinds").a("maxlength", "30").a("autocomplete", "off").a("placeholder", "Mock, Test, End of topic"));
    let kind_list = el("datalist").a("id", "g-kinds");
    for k in &kinds { let _ = kind_list.append_child(&el("option").a("value", k)); }
    let grade_in = input(el("input").a("type", "text").a("id", "g-grade").a("maxlength", "1").a("autocomplete", "off").a("placeholder", "1–9 or U").s("text-transform:uppercase"));
    let today = today_key();
    let date = input(el("input").a("type", "date").a("id", "g-date").a("max", &today));
    date.set_value(&today);
    let title = input(el("input").a("type", "text").a("id", "g-title").a("maxlength", "60").a("autocomplete", "off").a("placeholder", "Paper 1, June 2023"));
    let marks = input(el("input").a("type", "number").a("id", "g-marks").a("min", "0").a("step", "any"));
    let out_of = input(el("input").a("type", "number").a("id", "g-out").a("min", "1").a("step", "any"));
    if let Some(e) = &editing {
        kind.set_value(&e.kind); grade_in.set_value(&grade_text(e.grade)); date.set_value(&e.date); title.set_value(&e.title);
        marks.set_value(&e.marks.map(ns).unwrap_or_default());
        out_of.set_value(&e.out_of.filter(|o| *o != 0.0).map(ns).unwrap_or_default());
    }
    let form = el("form").c("g-form")
        .k(&field("Grade", &grade_in)).k(&field("Type", &kind)).k(&kind_list).k(&field("Date", &date))
        .k(&field("Name (optional)", &title)).k(&field("Marks", &marks)).k(&field("Out of", &out_of))
        .k(&el("button").a("type", "submit").c("btn primary").t(if editing.is_some() { "Save changes" } else { "Add result" }));
    if editing.is_some() {
        let _ = form.append_child(&el("button").a("type", "button").c("btn").t("Cancel").on("click", |_| { lm(|l| l.grade_edit = None); render_grades(); }));
    }
    {
        let (gi, kd, dt, tl, mk, ot) = (grade_in.clone(), kind.clone(), date.clone(), title.clone(), marks.clone(), out_of.clone());
        let (edit, sid) = (editing.as_ref().map(|e| e.id.clone()), sj.id.clone());
        on(&form, "submit", move |e| {
            e.prevent_default();
            let gv = gi.value().trim().to_uppercase();
            if !(gv.len() == 1 && "123456789U".contains(&gv)) { toast("Type a grade from 1 to 9, or U."); pulse(&gi, "nope"); let _ = gi.focus(); return; }
            let mkv = if mk.value().is_empty() { None } else { Some(num_str(&mk.value())) };
            let otv = if ot.value().is_empty() { None } else { Some(num_str(&ot.value())) };
            if mkv.is_none() != otv.is_none() { toast("Fill in both marks and out of, or leave both empty."); pulse(if mkv.is_none() { &mk } else { &ot }, "nope"); return; }
            if let (Some(m), Some(o)) = (mkv, otv) { if !(o > 0.0 && m >= 0.0 && m <= o) { toast("Marks must be between 0 and the total."); pulse(&mk, "nope"); return; } }
            let k = kd.value().trim().to_string();
            let d = dt.value();
            let rec = Grade {
                id: String::new(), subject_id: sid.clone(), kind: if k.is_empty() { "Test".into() } else { k }, title: tl.value().trim().to_string(),
                date: if d.is_empty() { today_key() } else { d }, grade: if gv == "U" { 0 } else { gv.parse().unwrap_or(0) }, marks: mkv, out_of: otv, extra: Extra::new(),
            };
            let was_edit = edit.is_some();
            sm(|s| match &edit {
                Some(id) => if let Some(g) = s.grades.iter_mut().find(|g| &g.id == id) { g.kind = rec.kind; g.title = rec.title; g.date = rec.date; g.grade = rec.grade; g.marks = rec.marks; g.out_of = rec.out_of; },
                None => s.grades.push(Grade { id: uid(), ..rec }),
            });
            lm(|l| l.grade_edit = None);
            persist(); render_grades(); toast(if was_edit { "Result updated." } else { "Result added." });
        });
    }
    let _ = body.append_child(&el("h2").s("margin-top:var(--s-5)").t(if editing.is_some() { "Edit result" } else { "Add a result" }));
    let _ = body.append_child(&el("div").c("block pad").k(&form));
    if editing.is_some() { let gi = grade_in.clone(); timeout(0, move || { let _ = gi.focus(); }); }

    /* chart: one column of 9 tiles per result, latest 12 */
    if m.n > 0 {
        let chart = el("div").c("g-chart").s(&format!("--c:{colour}"));
        for x in m.list.iter().skip(m.n.saturating_sub(12)) {
            let stack = el("div").c("g-stack");
            for k in (1..=9).rev() { let _ = stack.append_child(&el("i").c(&format!("{}{}", if k <= x.grade { "on" } else { "" }, if k == t { " tgt" } else { "" }))); }
            let label = format!("{} · {} · grade {}", if x.title.is_empty() { &x.kind } else { &x.title }, grade_line(x), grade_text(x.grade));
            let _ = chart.append_child(&el("div").c("g-col").a("title", &label).a("role", "img").a("aria-label", &label)
                .k(&el("span").c("g-val").t(&grade_text(x.grade))).k(&stack).k(&el("span").c("g-date").t(&short_date(&x.date))));
        }
        let note = format!("{}{}", if t > 0 { format!("Dashed tile: your target, grade {t}. ") } else { String::new() }, if m.n > 12 { format!("Showing the latest 12 of {}.", m.n) } else { String::new() });
        let _ = body.append_child(&el("div").c("block pad").s("margin-top:var(--s-4)").k(&chart).k(&el("p").c("note").s("margin-top:var(--s-3)").t(&note)));
    }

    /* history, newest first */
    if m.n > 0 {
        let ul = el("ul");
        for x in m.list.iter().rev() {
            let (id1, id2) = (x.id.clone(), x.id.clone());
            let del = el("button").a("type", "button").c("x").a("title", "Delete").a("aria-label", "Delete result").t("×")
                .on("click", move |_| remove_with_undo(grade_list, "", &id1, "Result deleted.", render_grades));
            let edit = el("button").a("type", "button").c("x").a("title", "Edit").a("aria-label", "Edit result").t("✎")
                .on("click", move |_| { lm(|l| l.grade_edit = Some(id2.clone())); render_grades(); });
            let _ = ul.append_child(&el("li").c("row").k(&el("span").c("g-badge").t(&grade_text(x.grade)))
                .k(&el("span").c("grow").x(if x.title.is_empty() { &x.kind } else { &x.title }).k(&el("span").c("sec").t(&grade_line(x)))).k(&edit).k(&del));
        }
        let _ = body.append_child(&el("h2").s("margin-top:var(--s-5)").t("History"));
        let _ = body.append_child(&el("div").c("block").k(&ul));
    }
}
