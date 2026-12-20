// Topics: confidence ratings per specification topic, revision dates and what is due.
use crate::prelude::*;

/// Only topics for subjects on your list. Ratings for removed subjects are kept, so adding the subject back restores them.
pub fn picked(s: &State, name: &str) -> bool { let n = name.to_lowercase(); s.subjects.iter().any(|x| x.name.to_lowercase() == n) }
/// Two optional lists (setup or Settings): the GCSE specifications, and custom lists people build themselves.
/// With both off there is no Topics tab and nothing else counts or suggests topics.
pub fn gcse(s: &State) -> bool { s.n("topicList") != 0.0 }
pub fn custom(s: &State) -> bool { s.n("ownTopics") != 0.0 }
pub fn uni(s: &State) -> bool { s.n("uniTopics") != 0.0 }
pub fn enabled(s: &State) -> bool { gcse(s) || custom(s) || uni(s) }
pub fn is_own(m: &Module) -> bool { m.extra.get("own").and_then(|v| v.as_bool()).unwrap_or(false) }
pub fn is_uni(m: &Module) -> bool { m.extra.get("uni").and_then(|v| v.as_bool()).unwrap_or(false) }
fn shown(s: &State, m: &Module) -> bool { picked(s, &m.subject) && if is_own(m) { custom(s) } else if is_uni(m) { uni(s) } else { gcse(s) } }
pub fn my_mods(s: &State) -> Vec<&Module> { s.modules.iter().filter(|m| shown(s, m)).collect() }
fn module_list<'a>(s: &'a mut State, _: &str) -> Option<&'a mut Vec<Module>> { Some(&mut s.modules) }
/// Short names for the GCSE tabs that would not fit.
fn tab_label(name: &str) -> &str { match name { "Computer Science" => "Comp Sci", "Design and Technology" => "D&T", n => n } }
/// One tab per subject on the list that has something to show: its GCSE specification, a university module, or a custom list.
fn tab_subjects(s: &State) -> Vec<String> {
    let listed: std::collections::HashSet<String> = s.modules.iter().filter(|m| !is_own(m) && if is_uni(m) { uni(s) } else { gcse(s) }).map(|m| m.subject.clone()).collect();
    s.subjects.iter().map(|x| x.name.clone()).filter(|n| custom(s) || listed.contains(n)).collect()
}
pub fn is_due(s: &State, t: &Topic) -> bool {
    t.level > 0 && match &t.revised { None => true, Some(r) if r.is_empty() => true, Some(r) => days_since(r) > s.n("staleDays") }
}
fn needs_attention(s: &State, t: &Topic) -> bool { (t.level > 0 && t.level < 3) || is_due(s, t) }
pub fn due_count() -> usize { let s = st(); my_mods(&s).iter().map(|m| m.topics.iter().filter(|t| is_due(&s, t)).count()).sum() }
pub fn revised_text(t: &Topic) -> String {
    let Some(r) = t.revised.as_deref().filter(|r| !r.is_empty()) else { return "Not revised yet".into() };
    let d = days_since(r);
    if d <= 0.0 { "Revised today".into() } else if d == 1.0 { "Revised yesterday".into() } else if d < 14.0 { format!("Revised {} days ago", ns(d)) } else { format!("Revised {} weeks ago", ns((d / 7.0).floor())) }
}
fn with_topic(id: &str, f: impl FnOnce(&mut Topic)) {
    sm(|s| { if let Some(t) = s.modules.iter_mut().flat_map(|m| m.topics.iter_mut()).find(|t| t.id == id) { f(t); } });
}
fn set_level(id: &str, n: i64) {
    let today = today_key();
    with_topic(id, |t| { t.level = if t.level == n { n - 1 } else { n }; t.revised = Some(today); });
    persist(); render_topics(); study::render_today();
}
fn after_topic() { render_topics(); study::render_today(); }
fn topic_list<'a>(s: &'a mut State, mid: &str) -> Option<&'a mut Vec<Topic>> { s.modules.iter_mut().find(|m| m.id == mid).map(|m| &mut m.topics) }

/// The Orbit desktop app calls this with Papers results: [{ code: 'B5.1', pct: 0-100 }, ...]. It only ever raises a topic's confidence.
pub fn orbit_papers(list: &serde_json::Value) -> u32 {
    let Some(a) = list.as_array() else { return 0 };
    let mut by = std::collections::HashMap::new();
    for r in a {
        if let (Some(code), Some(p)) = (r.get("code").and_then(|c| c.as_str()), r.get("pct")) {
            let pct = js_number(Some(p));
            if pct.is_finite() { by.insert(code.to_string(), pct); }
        }
    }
    let changed = sm(|s| {
        let mut n = 0;
        for t in s.modules.iter_mut().flat_map(|m| m.topics.iter_mut()) {
            if let Some(p) = by.get(&t.code) {
                let lvl = if *p >= 85.0 { 4 } else if *p >= 65.0 { 3 } else if *p >= 40.0 { 2 } else { 1 };
                if lvl > t.level { t.level = lvl; n += 1; }
            }
        }
        n
    });
    if changed > 0 { persist(); render_topics(); study::render_today(); }
    changed
}

fn pct(topics: &[&Topic]) -> f64 { if topics.is_empty() { 0.0 } else { jround(topics.iter().map(|t| t.level as f64 / 4.0).sum::<f64>() / topics.len() as f64 * 100.0) } }

pub fn render_topics() {
    side::render_up_next();
    {
        let s = st();
        let tabs = tab_subjects(&s);
        let seg = by_id("topic-subjects");
        clear(&seg);
        for n in &tabs {
            let v = n.clone();
            let _ = seg.append_child(&el("button").a("type", "button").a("data-ts", n).t(tab_label(n)).on("click", move |_| { sm(|s| s.ui.set("topicSubject", &v)); persist(); render_topics(); }));
        }
        let fix = if !tabs.iter().any(|n| n == s.u("topicSubject")) { Some(tabs.first().cloned().unwrap_or_default()) } else { None };
        drop(s);
        if let Some(v) = fix { sm(|s| s.ui.set("topicSubject", &v)); }
    }
    let (edit_mode, collapsed) = lm(|l| (l.edit_mode, l.collapsed.clone()));
    let s = st();
    let subj = s.u("topicSubject").to_string();
    let filter = s.u("topicFilter").to_string();
    let mods: Vec<&Module> = s.modules.iter().filter(|m| m.subject == subj && shown(&s, m)).collect();
    let spec = if gcse(&s) { spec_note(&subj) } else { String::new() };
    let spec = if spec.is_empty() && mods.iter().any(|m| is_uni(m)) { uni_note() } else { spec };
    set_text(&by_id("topic-spec"), &if !spec.is_empty() { spec } else if custom(&s) { "Your own list. Turn on Edit list to add sections and topics.".into() } else { String::new() });
    for b in kids(&by_id("topic-subjects")) { pressed(&b, attr(&b, "data-ts") == subj); }
    for b in kids(&by_id("topic-filter")) { pressed(&b, attr(&b, "data-tf") == filter); }
    pressed(&by_id("topic-edit"), edit_mode);
    set_text(&by_id("topic-edit"), if edit_mode { "Done editing" } else { "Edit list" });

    let all: Vec<&Topic> = mods.iter().flat_map(|m| m.topics.iter()).collect();
    set_text(&by_id("tile-conf"), &format!("{} of {}", all.iter().filter(|t| t.level >= 3).count(), all.len()));
    set_text(&by_id("tile-due"), &all.iter().filter(|t| is_due(&s, t)).count().to_string());
    set_text(&by_id("tile-new"), &all.iter().filter(|t| t.level == 0).count().to_string());
    set_text(&by_id("topic-overall"), &if all.is_empty() { String::new() } else { format!("{}% overall", ns(pct(&all))) });

    let host = by_id("topic-list");
    clear(&host);
    let today = today_key();
    let mut shown = 0;
    for m in &mods {
        let rows: Vec<&Topic> = m.topics.iter().filter(|t| filter == "all" || (filter == "attention" && needs_attention(&s, t)) || (filter == "new" && t.level == 0)).collect();
        let own = is_own(m);
        if rows.is_empty() && !edit_mode { continue; }
        shown += 1;
        let mt: Vec<&Topic> = m.topics.iter().collect();
        let mavg = pct(&mt);
        let det: web_sys::HtmlDetailsElement = into(el("details").c("block mod"));
        if !collapsed.contains(&m.id) { det.set_open(true); }
        {
            let (d2, mid) = (det.clone(), m.id.clone());
            on(&det, "toggle", move |_| { let open = d2.open(); lm(|l| if open { l.collapsed.remove(&mid); } else { l.collapsed.insert(mid.clone()); }); });
        }
        let bar = el("div").c("bar").a("role", "img").a("aria-label", &format!("{} percent", ns(mavg))).k(&fill_bar(el("i").s(&format!("width:{}%", ns(mavg)))));
        let _ = det.append_child(&el("summary")
            .k(&el("span").c("code").t(&m.code)).k(&el("span").c("m-title").t(&m.title)).k(&bar)
            .k(&el("span").c("pct").t(&format!("{}%", ns(mavg)))).k(&el("span").c("chev").a("aria-hidden", "true")));
        let body = el("div").c("mod-body");
        for t in rows {
            let ctl = el("div").c("dots-ctl").a("role", "group").a("aria-label", &format!("Confidence for {}", t.code));
            for n in 1..=4i64 {
                let id = t.id.clone();
                let _ = ctl.append_child(&el("button").a("type", "button").c("dot-btn").a("aria-pressed", if t.level >= n { "true" } else { "false" })
                    .a("title", LEVELS[n as usize]).a("aria-label", &format!("{}: {}", t.code, LEVELS[n as usize])).a("data-key", &format!("{}-{}", t.id, n)).k(&el("i"))
                    .on("click", move |_| { lm(|l| l.focus_key = Some(format!("{}-{}", id, n))); set_level(&id, n); }));
            }
            let due = is_due(&s, t);
            let is_today = t.revised.as_deref() == Some(today.as_str());
            let rev = el("span").c("rev").x(&revised_text(t));
            if due { let _ = rev.append_child(&text(" · ")); let _ = rev.append_child(&el("b").t("Due")); }
            let rev_btn = el("button").a("type", "button").c("btn plain rbtn").t(if is_today { "Revised" } else { "Mark revised" }).a("data-key", &format!("{}-r", t.id));
            set_disabled(&rev_btn, is_today);
            {
                let id = t.id.clone();
                on(&rev_btn, "click", move |_| { let d = today_key(); with_topic(&id, |t| t.revised = Some(d)); persist(); render_topics(); study::render_today(); });
            }
            let row = el("div").c(if edit_mode { "trow editing" } else { "trow" })
                .k(&el("span").c("tcode").t(&t.code)).k(&el("span").c("ttitle").t(&t.title)).k(&ctl)
                .k(&el("span").c("lvl").t(LEVELS[t.level.clamp(0, 4) as usize])).k(&rev).k(&rev_btn);
            if edit_mode {
                let (id, mid) = (t.id.clone(), m.id.clone());
                let _ = row.append_child(&el("button").a("type", "button").c("x").a("title", "Remove topic").a("aria-label", &format!("Remove {}", t.code)).t("×")
                    .on("click", move |_| remove_with_undo(topic_list, &mid, &id, "Topic removed.", after_topic)));
            }
            let _ = body.append_child(&row);
        }
        if edit_mode {
            let (uc, ut) = (format!("add-code-{}", m.id), format!("add-title-{}", m.id));
            let code = input(el("input").a("type", "text").a("id", &uc).a("maxlength", "12").a("placeholder", &if m.code.is_empty() { "Optional".to_string() } else { format!("{}.x", m.code) }));
            let title = input(el("input").a("type", "text").a("id", &ut).a("maxlength", "120"));
            let add = {
                let (code, title, mid, mcode) = (code.clone(), title.clone(), m.id.clone(), m.code.clone());
                el("button").a("type", "button").c("btn").t("Add topic").on("click", move |_| {
                    let tt = title.value().trim().to_string();
                    if tt.is_empty() { return; }
                    let c = code.value().trim().to_string();
                    let c = if c.is_empty() { mcode.clone() } else { c };
                    sm(|s| if let Some(m) = s.modules.iter_mut().find(|m| m.id == mid) { m.topics.push(Topic { id: uid(), code: c, title: tt, level: 0, revised: None, extra: Extra::new() }); });
                    persist(); render_topics();
                })
            };
            let _ = body.append_child(&el("div").c("addtopic")
                .k(&el("div").c("field").k(&el("label").c("label").a("for", &uc).t("Code")).k(&code))
                .k(&el("div").c("field").k(&el("label").c("label").a("for", &ut).t(&format!("New topic in {}", if m.code.is_empty() { &m.title } else { &m.code }))).k(&title))
                .k(&add));
            if own {
                let (mid, msg) = (m.id.clone(), format!("{} removed.", m.title));
                let _ = body.append_child(&el("button").a("type", "button").c("btn plain danger").t("Remove section")
                    .on("click", move |_| remove_with_undo(module_list, "", &mid, &msg, after_topic)));
            }
        }
        let _ = det.append_child(&body);
        let _ = host.append_child(&det);
    }
    if edit_mode && custom(&s) && !subj.is_empty() { let _ = host.append_child(&section_form(&subj)); }
    if shown == 0 && !edit_mode {
        let none = if subj.is_empty() { "Add a subject in Settings to start a topic list." } else if mods.is_empty() && custom(&s) { "No topics yet. Turn on Edit list, add a section, then add topics to it." } else { "No topics in this subject. Turn on Edit list to add some." };
        let _ = host.append_child(&el("p").c("empty").t(match filter.as_str() { "attention" => "Nothing needs attention right now.", "new" => "Every topic here has been started.", _ => none }));
    }
    drop(s);
    if let Some(k) = lm(|l| l.focus_key.take()) {
        if let Some(f) = query_all(&host, "[data-key]").into_iter().find(|e| attr(e, "data-key") == k) { if !disabled(&f) { focus(&f); } }
    }
}

/// Edit mode with custom lists on: a form that starts a new section for this subject.
fn section_form(subj: &str) -> web_sys::Element {
    let code = input(el("input").a("type", "text").a("id", "add-sec-code").a("maxlength", "12").a("placeholder", "Optional"));
    let title = input(el("input").a("type", "text").a("id", "add-sec-title").a("maxlength", "120"));
    let (c2, t2, sj) = (code.clone(), title.clone(), subj.to_string());
    el("form").c("block pad addtopic addsec")
        .k(&el("div").c("field").k(&el("label").c("label").a("for", "add-sec-code").t("Code")).k(&code))
        .k(&el("div").c("field").k(&el("label").c("label").a("for", "add-sec-title").t(&format!("New section in {subj}"))).k(&title))
        .k(&el("button").a("type", "submit").c("btn").t("Add section"))
        .on("submit", move |e| {
            e.prevent_default();
            let tt: String = t2.value().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect();
            if tt.is_empty() { pulse(&t2, "nope"); let _ = t2.focus(); return; }
            let c: String = c2.value().trim().chars().take(12).collect();
            let mut extra = Extra::new(); extra.insert("own".into(), serde_json::Value::Bool(true));
            sm(|s| s.modules.push(Module { id: uid(), subject: sj.clone(), code: c, title: tt, topics: vec![], extra }));
            persist(); render_topics();
            if let Some(f) = opt_id("add-sec-title") { focus(&f); }
        })
}

pub fn bind() {
    for b in kids(&by_id("topic-filter")) {
        let v = attr(&b, "data-tf");
        on(&b, "click", move |_| { sm(|s| s.ui.set("topicFilter", &v)); persist(); render_topics(); });
    }
    on_id("topic-edit", "click", |_| { lm(|l| l.edit_mode = !l.edit_mode); render_topics(); });
    on_id("topic-choose", "click", |_| { shell::set_view("settings"); by_id("sub-list").scroll_into_view(); });
    on_id("topics-reset", "click", |_| {
        confirm_sheet("Reset all topics?", "This clears every rating and revision date and restores the default lists. Your custom lists are kept.", "Reset topics", || {
            sm(|s| {
                let own: Vec<Module> = s.modules.iter().filter(|m| is_own(m)).cloned().collect();
                let had_uni = s.modules.iter().any(is_uni);
                s.modules = seed_modules();
                if had_uni { s.modules.extend(uni_modules()); }
                s.modules.extend(own);
            });
            persist(); render_topics(); study::render_today(); toast("Topics reset to the default lists.");
        });
    });
}
