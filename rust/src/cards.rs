// Orbit: flashcards. Decks and their cards, import and export, and four ways to study: Learn, Flashcards, Test and Match.
// The rules (when a card is due, how an answer is marked) are in cards_core.rs; this file is the page.
use crate::cards_core::*;
use crate::js;
use crate::prelude::*;
use std::collections::VecDeque;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, HtmlTextAreaElement, KeyboardEvent};

const TRICKY: &str = "\u{1}tricky";
const RATINGS: [&str; 4] = ["Again", "Hard", "Good", "Easy"];
const PAIRS: usize = 6;

#[derive(Clone, Copy, PartialEq)]
enum Page { Home, NewDeck, Deck, EditDeck, Import, Study, TestSetup, Test, TestDone, Match }
#[derive(Clone, PartialEq)]
enum Phase { Choose(Vec<String>), Chosen(Vec<String>, usize), Type, Checked(u8, Vec<(String, bool)>), Front, Back, Done }
#[derive(Clone)]
struct Item { id: String, choose: bool }
#[derive(Clone)]
struct Session { learn: bool, ahead: bool, queue: VecDeque<Item>, now: Option<Item>, phase: Phase, typed: String, done: usize }
struct Undo { deck: String, card: String, prev: Option<Progress>, day: Option<String>, session: Session }

enum Ask { Choose(Vec<String>), TrueFalse(String), Type }
struct Quiz { id: String, ask: Ask, given: String, right: bool, rating: Option<u8>, prev: Option<Progress> }
struct Game { left: Vec<(String, String)>, right: Vec<(String, String)>, pick: [Option<usize>; 2], done: Vec<String>, start: f64, secs: Option<f64>, best: bool }

struct Cards {
    page: Page, deck: String, topic: String, search: String, adding: bool, editing: Option<String>, import: String,
    session: Option<Session>, undo: Option<Undo>, quiz: Vec<Quiz>, at: usize, game: Option<Game>,
}
static C: G<Cards> = G::new();
fn cm<R>(f: impl FnOnce(&mut Cards) -> R) -> R { f(&mut C.get_mut()) }

/* ---------- data ---------- */
fn deck_id() -> String { C.get().deck.clone() }
fn deck<'a>(s: &'a State, id: &str) -> Option<&'a Deck> { s.decks.iter().find(|d| d.id == id) }
fn with_deck(id: &str, f: impl FnOnce(&mut Deck)) { sm(|s| if let Some(d) = s.decks.iter_mut().find(|d| d.id == id) { f(d); }); }
fn deck_list<'a>(s: &'a mut State, _: &str) -> Option<&'a mut Vec<Deck>> { Some(&mut s.decks) }
fn card_list<'a>(s: &'a mut State, key: &str) -> Option<&'a mut Vec<Card>> { s.decks.iter_mut().find(|d| d.id == key).map(|d| &mut d.cards) }
fn in_topic(c: &Card, t: &str) -> bool { t.is_empty() || c.topic == t || (t == TRICKY && is_tricky(c)) }
fn topics_of(d: &Deck) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for c in &d.cards { if !c.topic.is_empty() && !v.contains(&c.topic) { v.push(c.topic.clone()); } }
    v
}
fn count(n: usize, noun: &str) -> String { format!("{n} {noun}{}", if n == 1 { "" } else { "s" }) }
fn show_day(k: &str) -> String { ldate(&parse_key(k), &[("day", "numeric"), ("month", "long"), ("year", "numeric")]) }
fn shuffle<T>(v: &mut [T]) { for i in (1..v.len()).rev() { v.swap(i, (rand() * (i + 1) as f64) as usize % (i + 1)); } }

/// Rate a card and mark today as studied. Gives back what it replaced, so it can be undone.
fn rate_card(deck_id: &str, card: &str, rating: u8, from: Option<Option<Progress>>) -> Option<(Option<Progress>, Option<String>)> {
    let today = today_key();
    let out = sm(|s| {
        let d = s.decks.iter_mut().find(|d| d.id == deck_id)?;
        let exam = d.exam_date.clone();
        let c = d.cards.iter_mut().find(|c| c.id == card)?;
        let prev = from.unwrap_or_else(|| c.progress.clone());
        c.progress = Some(rate(prev.as_ref(), rating, &today, exam.as_deref()));
        let day = if s.card_days.contains(&today) { None } else { s.card_days.push(today.clone()); Some(today.clone()) };
        Some((prev, day))
    });
    persist();
    out
}

/* ---------- drawing helpers ---------- */
fn add(p: &Element, e: Element) { let _ = p.append_child(&e); }
fn btn(label: &str, class: &str, f: impl Fn() + 'static) -> Element { el("button").a("type", "button").c(&format!("btn {class}")).t(label).on("click", move |_| f()) }
fn field(label: &str, id: &str, control: Element) -> Element { el("div").c("field").k(&el("label").c("label").a("for", id).t(label)).k(&control.a("id", id)) }
fn area(rows: &str, value: &str) -> Element { let e = el("textarea").a("rows", rows); e.unchecked_ref::<HtmlTextAreaElement>().set_value(value); e }
fn area_value(id: &str) -> String { by_id(id).unchecked_into::<HtmlTextAreaElement>().value().trim().to_string() }
fn head(title: &str, sub: &str) { set_text(&by_id("cards-title"), title); set_text(&by_id("cards-sub"), sub); hide(&by_id("cards-sub"), sub.is_empty()); }
fn stat(value: &str, label: &str) -> Element { el("div").k(&el("span").c("stat-sm").t(value)).k(&el("span").c("label").t(label)) }
fn key(k: &str) -> Element { el("kbd").a("aria-hidden", "true").t(k) }
fn go(p: Page) {
    cm(|c| { c.page = p; c.adding = false; c.editing = None; if p != Page::Study { c.session = None; c.undo = None; } if p != Page::Match { c.game = None; } });
    render_cards();
    win().scroll_to_with_x_and_y(0.0, 0.0);
}

pub fn render_cards() {
    hush();
    let known = { let id = deck_id(); let s = st(); deck(&s, &id).is_some() };
    if !known && !matches!(C.get().page, Page::Home | Page::NewDeck) { cm(|c| { c.page = Page::Home; c.session = None; c.undo = None; c.game = None; }); }
    let body = by_id("cards-body");
    clear(&body);
    let page = C.get().page;
    match page {
        Page::Home => home(&body), Page::NewDeck => { head("New deck", ""); deck_form(&body, None); }
        Page::Deck | Page::EditDeck => deck_page(&body, page == Page::EditDeck), Page::Import => import_page(&body), Page::Study => study_page(&body),
        Page::TestSetup => test_setup(&body), Page::Test => test_page(&body), Page::TestDone => test_done(&body), Page::Match => match_page(&body),
    }
    if st().u("view") == "cards" { if let Some(e) = query("#cards-body [data-focus]") { focus(&e); } }
}
/// New data came from the account: what "Undo last rating" would put back is out of date.
pub fn after_apply() { cm(|c| c.undo = None); if st().u("view") == "cards" { render_cards(); } }

/* ---------- home ---------- */
fn home(body: &Element) {
    let (s, today) = (st(), today_key());
    head("Cards", "Flashcards that come back just before you would forget them.");
    if s.decks.is_empty() {
        add(body, el("div").c("block pad cards-gap").k(&el("p").c("cards-p").t("Make a deck to begin. You can then import cards from a text file or write your own."))
            .k(&el("div").k(&btn("New deck", "primary", || go(Page::NewDeck)))));
        return;
    }
    let due: usize = s.decks.iter().map(|d| d.cards.iter().filter(|c| is_due(c, &today, d.exam_date.as_deref())).count()).sum();
    let new: usize = s.decks.iter().map(|d| new_left(d, &today)).sum();
    let run = streak(&s.card_days, &today);
    add(body, el("div").c("block pad").k(&el("div").c("trio cards-trio").k(&stat(&due.to_string(), "Due today")).k(&stat(&new.to_string(), "New today")).k(&stat(&count(run as usize, "day"), "Card streak"))));
    let list = el("ul");
    for d in &s.decks {
        let due = d.cards.iter().filter(|c| is_due(c, &today, d.exam_date.as_deref())).count();
        let seen = d.cards.iter().filter(|c| c.progress.is_some()).count();
        let pct = if d.cards.is_empty() { 0 } else { seen * 100 / d.cards.len() };
        let id = d.id.clone();
        let sub = format!("{due} due, {} new today{}", new_left(d, &today), d.exam_date.as_ref().map(|e| format!(", exam {}", show_day(e))).unwrap_or_default());
        list.append_child(&el("li").c("g-row").k(&el("button").a("type", "button")
            .k(&el("span").c("grow cards-name").x(&d.name).k(&el("span").c("sec").t(&sub)))
            .k(&el("span").c("bar").k(&el("i").s(&format!("width:{pct}%"))))
            .k(&el("span").c("label num").t(&format!("{seen} of {} learned", d.cards.len())))
            .on("click", move |_| { cm(|c| { c.deck = id.clone(); c.topic.clear(); c.search.clear(); }); go(Page::Deck); }))).unwrap();
    }
    add(body, el("div").k(&el("h2").t("Decks")).k(&el("div").c("block").k(&list)));
    add(body, el("div").k(&btn("New deck", "primary", || go(Page::NewDeck))));
}

fn deck_form(body: &Element, d: Option<&Deck>) {
    let name = el("input").a("type", "text").a("maxlength", "80").a("autocomplete", "off").a("required", "").a("data-focus", "").a("value", d.map_or("", |d| &d.name));
    let exam = el("input").a("type", "date").a("value", d.and_then(|d| d.exam_date.as_deref()).unwrap_or(""));
    let new = el("input").a("type", "number").a("min", "0").a("max", "999").a("required", "").a("value", &d.map_or(10, |d| d.new_per_day).to_string());
    let id = d.map(|d| d.id.clone());
    let back = if d.is_some() { Page::Deck } else { Page::Home };
    let form = el("form").c("block pad cards-gap")
        .k(&el("div").c("g-form").k(&field("Deck name", "deck-name", name)).k(&field("Exam date (optional)", "deck-exam", exam)).k(&field("New cards a day", "deck-new", new)))
        .k(&el("p").c("note").t("With an exam date, Orbit works out the daily number for you, so you meet every card two days before the exam."))
        .k(&el("div").c("cards-row").k(&el("button").a("type", "submit").c("btn primary").t(if d.is_some() { "Save deck" } else { "Create deck" })).k(&btn("Cancel", "", move || go(back))))
        .on("submit", move |e| {
            e.prevent_default();
            let name = inp("deck-name").value().trim().to_string();
            if name.is_empty() { pulse(&by_id("deck-name"), "nope"); return; }
            let exam = Some(inp("deck-exam").value()).filter(|v| day_num(v).is_some());
            let new = num_str(&inp("deck-new").value()).clamp(0.0, 999.0) as i64;
            match &id {
                Some(id) => with_deck(id, |d| { d.name = name; d.exam_date = exam; d.new_per_day = new; }),
                None => { let id = uid(); cm(|c| { c.deck = id.clone(); c.topic.clear(); c.search.clear(); }); sm(|s| s.decks.push(Deck { id, name, exam_date: exam, new_per_day: new, cards: vec![], best_match: None, extra: Extra::new() })); }
            }
            persist();
            go(Page::Deck);
        });
    add(body, form);
}

/* ---------- one deck ---------- */
fn deck_page(body: &Element, editing: bool) {
    let (s, today, id) = (st(), today_key(), deck_id());
    let Some(d) = deck(&s, &id) else { return };
    let (topic, adding) = { let c = C.get(); (c.topic.clone(), c.adding) };
    head(&d.name, &format!("{}{}", count(d.cards.len(), "card"), d.exam_date.as_ref().map(|e| format!(", exam {}", show_day(e))).unwrap_or_else(|| format!(", {} new a day", d.new_per_day))));
    add(body, el("div").k(&btn("All decks", "", || go(Page::Home))));
    if editing { deck_form(body, Some(d)); return; }

    if !d.cards.is_empty() {
        let mine: Vec<&Card> = d.cards.iter().filter(|c| in_topic(c, &topic)).collect();
        let due = mine.iter().filter(|c| is_due(c, &today, d.exam_date.as_deref())).count();
        let new = mine.iter().filter(|c| c.progress.is_none()).count().min(new_left(d, &today));
        let learned = mine.iter().filter(|c| c.progress.is_some()).count();
        let modes = el("div").c("cards-row");
        for (n, (label, page)) in [("Learn", Page::Study), ("Flashcards", Page::Study), ("Test", Page::TestSetup), ("Match", Page::Match)].into_iter().enumerate() {
            let b = btn(label, if n == 0 { "primary" } else { "" }, move || match page { Page::Study => start_session(n == 0, false), Page::Match => start_match(), p => go(p) });
            set_disabled(&b, mine.is_empty() || (n == 3 && match_cards(d, &topic).len() < 2));
            add(&modes, b);
        }
        add(body, el("div").c("block pad cards-gap")
            .k(&el("div").c("trio cards-trio").k(&stat(&due.to_string(), "Due today")).k(&stat(&new.to_string(), "New today")).k(&stat(&format!("{learned} of {}", mine.len()), "Learned"))
                .k(&stat(&d.best_match.map_or("–".into(), |b| format!("{}s", to_fixed(b, 1))), "Best Match")))
            .k(&el("div").c("cards-topic").k(&topic_picker(d, &topic))).k(&modes));
    }

    let (e1, e2) = (id.clone(), id.clone());
    let export = btn("Export", "", move || {
        let (name, txt) = { let s = st(); let Some(d) = deck(&s, &e1) else { return }; (d.name.replace(|c: char| "<>:\"/\\|?*".contains(c), "-"), format_cards(&d.cards)) };
        if !download(&format!("{name}.txt"), "text/plain", &txt) { toast("This browser could not create the file."); }
    });
    set_disabled(&export, d.cards.is_empty());
    add(body, el("div").c("cards-row")
        .k(&btn("Add cards", if d.cards.is_empty() { "primary" } else { "" }, || { cm(|c| { c.adding = true; c.editing = None; }); render_cards(); }))
        .k(&btn("Import", if d.cards.is_empty() { "primary" } else { "" }, || { cm(|c| c.import.clear()); go(Page::Import); })).k(&export).k(&btn("Edit deck", "", || go(Page::EditDeck)))
        .k(&btn("Delete deck", "", move || { go(Page::Home); remove_with_undo(deck_list, "", &e2, "Deck deleted.", render_cards); })));
    if adding { add(body, el("div").c("block pad").k(&card_form(d, None))); }
    if d.cards.is_empty() { if !adding { add(body, el("p").c("block empty").t("No cards yet. Import a text file with one card per line, or add cards one at a time.")); } return; }

    let search = el("input").a("type", "text").a("autocomplete", "off").a("placeholder", "Question, answer or topic").a("value", &C.get().search)
        .on("input", |_| { let v = inp("cards-search").value(); cm(|c| { c.search = v; c.editing = None; }); draw_list(); });
    add(body, el("div").c("block").k(&el("div").c("cards-search pad").k(&field("Search cards", "cards-search", search)).k(&el("span").c("label").a("id", "cards-found").a("role", "status")))
        .k(&el("ul").c("cards-list").a("id", "cards-list")));
    drop(s);
    draw_list();
}
fn topic_picker(d: &Deck, topic: &str) -> Element {
    let pick = el("select").k(&opt("", "All topics")).k(&opt(TRICKY, &format!("Tricky ({})", d.cards.iter().filter(|c| is_tricky(c)).count())));
    for t in topics_of(d) { add(&pick, opt(&t, &t)); }
    pick.unchecked_ref::<web_sys::HtmlSelectElement>().set_value(topic);
    field("Study", "cards-topic", pick.on("change", |_| { let v = sel("cards-topic").value(); cm(|c| c.topic = v); render_cards(); }))
}
fn draw_list() {
    let (s, id) = (st(), deck_id());
    let (Some(d), Some(ul)) = (deck(&s, &id), opt_id("cards-list")) else { return };
    let (want, editing) = { let c = C.get(); (c.search.trim().to_lowercase(), c.editing.clone()) };
    clear(&ul);
    let shown: Vec<&Card> = d.cards.iter().filter(|c| [&c.question, &c.answer, &c.topic].iter().any(|t| t.to_lowercase().contains(&want))).collect();
    if let Some(f) = opt_id("cards-found") { set_text(&f, &if want.is_empty() { String::new() } else { format!("{} found", count(shown.len(), "card")) }); }
    if shown.is_empty() { add(&ul, el("li").c("empty").t("No cards match.")); }
    for c in shown {
        if editing.as_ref() == Some(&c.id) { add(&ul, el("li").c("pad").k(&card_form(d, Some(c)))); continue; }
        let (e, x, did) = (c.id.clone(), c.id.clone(), d.id.clone());
        add(&ul, el("li").c("row").k(&el("span").c("grow").k(&el("strong").t(&c.question)).k(&el("span").c("cards-a").t(&c.answer)).k(&el("span").c("sec").t(&c.topic)))
            .k(&btn("Edit", "plain", move || { cm(|c| { c.editing = Some(e.clone()); c.adding = false; }); draw_list(); if let Some(q) = opt_id("card-q") { focus(&q); } }).a("aria-label", &format!("Edit {}", c.question)))
            .k(&el("button").a("type", "button").c("x").a("title", "Delete").a("aria-label", &format!("Delete {}", c.question)).t("×")
                .on("click", move |_| remove_with_undo(card_list, &did, &x, "Card deleted.", render_cards))));
    }
}
fn card_form(d: &Deck, c: Option<&Card>) -> Element {
    let list = el("datalist").a("id", "card-topics");
    for t in topics_of(d) { add(&list, el("option").a("value", &t)); }
    let (did, cid) = (d.id.clone(), c.map(|c| c.id.clone()));
    let is_new = c.is_none();
    let q = area("2", c.map_or("", |c| &c.question));
    let q = if is_new { q.a("data-focus", "") } else { q };
    let close = move || { cm(|c| { c.adding = false; c.editing = None; }); if is_new { render_cards() } else { draw_list() } };
    el("form").c("cards-gap").k(&field("Question", "card-q", q)).k(&field("Answer", "card-a", area("2", c.map_or("", |c| &c.answer))))
        .k(&field("Topic", "card-t", el("input").a("type", "text").a("list", "card-topics").a("autocomplete", "off").a("value", c.map_or("", |c| &c.topic)))).k(&list)
        .k(&el("div").c("cards-row").k(&el("button").a("type", "submit").c("btn primary").t(if is_new { "Add card" } else { "Save card" })).k(&btn(if is_new { "Done" } else { "Cancel" }, "", close)))
        .on("submit", move |e| {
            e.prevent_default();
            let (question, answer, topic) = (area_value("card-q"), area_value("card-a"), inp("card-t").value().trim().to_string());
            for (v, id) in [(&question, "card-q"), (&answer, "card-a")] { if v.is_empty() { pulse(&by_id(id), "nope"); focus(&by_id(id)); return; } }
            with_deck(&did, |d| match &cid {
                Some(id) => if let Some(c) = d.cards.iter_mut().find(|c| c.id == *id) { c.question = question; c.answer = answer; c.topic = topic.clone(); },
                None => d.cards.push(Card { id: uid(), question, answer, topic: topic.clone(), progress: None }),
            });
            persist();
            cm(|c| c.editing = None);
            render_cards();
            if is_new { inp("card-t").set_value(&topic); }   // ready for the next card on the same topic
        })
}

/* ---------- import ---------- */
fn import_page(body: &Element) {
    let id = deck_id();
    head("Import cards", "One card per line: question, answer, topic, with a tab between each. The topic can be left out.");
    let text = C.get().import.clone();
    let file = el("input").a("type", "file").a("accept", ".txt,.tsv,text/plain").a("data-focus", "").on("change", |_| {
        let Some(f) = inp("cards-file").files().and_then(|l| l.get(0)) else { return };
        spawn_local(async move {
            let txt = JsFuture::from(f.text()).await.ok().and_then(|v| v.as_string()).unwrap_or_default();
            let Some(a) = opt_id("cards-paste") else { return };
            a.unchecked_ref::<HtmlTextAreaElement>().set_value(&txt);
            cm(|c| c.import = txt);
            draw_preview();
        });
    });
    let paste = area("5", &text).on("input", |_| { let v = by_id("cards-paste").unchecked_into::<HtmlTextAreaElement>().value(); cm(|c| c.import = v); draw_preview(); });
    add(body, el("div").c("block pad cards-gap").k(&field("Choose a text file", "cards-file", file)).k(&field("Or paste your cards here", "cards-paste", paste))
        .k(&el("div").c("cards-row").k(&btn("Import", "primary", move || do_import(&id)).a("id", "cards-import")).k(&btn("Cancel", "", || go(Page::Deck))).k(&el("span").c("label").a("id", "cards-ready").a("role", "status"))));
    add(body, el("div").c("stack").a("id", "cards-preview"));
    draw_preview();
}
fn draw_preview() {
    let r = parse_cards(&C.get().import);
    let (b, out) = (by_id("cards-import"), by_id("cards-preview"));
    set_disabled(&b, r.cards.is_empty());
    set_text(&b, &if r.cards.is_empty() { "Import".into() } else { format!("Import {}", count(r.cards.len(), "card")) });
    set_text(&by_id("cards-ready"), &if r.cards.is_empty() && r.failed.is_empty() { String::new() } else { format!("{} ready, {} failed", count(r.cards.len(), "card"), count(r.failed.len(), "line")) });
    clear(&out);
    if !r.failed.is_empty() {
        let ul = el("ul").c("cards-list");
        for (line, text, why) in &r.failed { add(&ul, el("li").c("row").k(&el("span").c("grow").k(&el("strong").t(&format!("Line {line}: {why}"))).k(&el("span").c("cards-a").t(text)))); }
        add(&out, el("div").k(&el("h2").t("Lines that failed")).k(&el("div").c("block").k(&ul)));
    }
    if !r.cards.is_empty() {
        let ul = el("ul").c("cards-list");
        for [q, a, t] in &r.cards { add(&ul, el("li").c("row").k(&el("span").c("grow").k(&el("strong").t(q)).k(&el("span").c("cards-a").t(a)).k(&el("span").c("sec").t(t)))); }
        add(&out, el("div").k(&el("h2").t("Preview")).k(&el("div").c("block").k(&ul)));
    }
}
fn do_import(id: &str) {
    let r = parse_cards(&C.get().import);
    let new: Vec<Card> = r.cards.into_iter().map(|[question, answer, topic]| Card { id: uid(), question, answer, topic, progress: None }).collect();
    // The account holds about 900 KB per person; past that nothing would sync at all. Studied cards take more room than new ones, so leave some.
    if settings::data_json(false).len() + serde_json::to_string(&new).map(|s| s.len()).unwrap_or(0) + new.len() * 130 > 850_000 {
        toast("That is too many cards for your account to sync. Import a smaller file."); return;
    }
    let n = new.len();
    with_deck(id, |d| d.cards.extend(new));
    persist();
    cm(|c| c.import.clear());
    go(Page::Deck);
    toast(&format!("Imported {}.", count(n, "card")));
}

/* ---------- Learn and Flashcards ---------- */
fn start_session(learn: bool, ahead: bool) {
    let queue = {
        let (s, today, id) = (st(), today_key(), deck_id());
        let Some(d) = deck(&s, &id) else { return };
        let topic = C.get().topic.clone();
        let mine: Vec<&Card> = d.cards.iter().filter(|c| in_topic(c, &topic)).collect();
        let due = |c: &&&Card| is_due(c, &today, d.exam_date.as_deref());
        let mut old: Vec<Item> = mine.iter().filter(|c| c.progress.is_some() && due(c) != ahead).map(|c| Item { id: c.id.clone(), choose: false }).collect();
        shuffle(&mut old);
        if !ahead { old.extend(mine.iter().filter(|c| c.progress.is_none()).take(new_left(d, &today)).map(|c| Item { id: c.id.clone(), choose: learn })); }
        VecDeque::from(old)
    };
    cm(|c| { c.undo = None; c.session = Some(Session { learn, ahead, queue, now: None, phase: Phase::Done, typed: String::new(), done: 0 }); });
    next_card();
    cm(|c| c.page = Page::Study);
    render_cards();
    win().scroll_to_with_x_and_y(0.0, 0.0);
}
/// The right answer among wrong ones that look like it, shuffled, and whether that makes a fair question.
fn choices(d: &Deck, c: &Card) -> (Vec<String>, bool) {
    let (mut v, fair) = decoys(d, c, &mut rand);
    v.push(c.answer.clone());
    shuffle(&mut v);
    (v, fair)
}
fn next_card() {
    loop {
        let Some(it) = cm(|c| c.session.as_mut().and_then(|s| { s.typed.clear(); s.now = s.queue.pop_front(); if s.now.is_none() { s.phase = Phase::Done; } s.now.clone() })) else { return };
        let learn = C.get().session.as_ref().is_some_and(|s| s.learn);
        let phase = {
            let (s, id) = (st(), deck_id());
            let Some(d) = deck(&s, &id) else { return };
            let Some(c) = d.cards.iter().find(|c| c.id == it.id) else { continue };   // deleted meanwhile
            let (ch, fair) = if it.choose { choices(d, c) } else { (vec![], false) };
            // with nothing similar to choose from, the answer would stand out, so type it instead
            if fair { Phase::Choose(ch) } else if learn { Phase::Type } else { Phase::Front }
        };
        cm(|c| if let Some(s) = c.session.as_mut() { s.phase = phase; });
        return;
    }
}
fn requeue(s: &mut Session, id: &str) { let at = s.queue.len().min(3); s.queue.insert(at, Item { id: id.into(), choose: false }); }
fn set_phase(p: Phase) { cm(|c| if let Some(s) = c.session.as_mut() { s.phase = p; }); render_cards(); }
fn choose(n: usize) {
    let Some(Phase::Choose(v)) = C.get().session.as_ref().map(|s| s.phase.clone()) else { return };
    if n < v.len() { set_phase(Phase::Chosen(v, n)); }
}
fn after_choice() {
    cm(|c| if let Some(s) = c.session.as_mut() { if let Some(it) = s.now.take() { requeue(s, &it.id); } });   // back in about three cards for a typed answer
    next_card();
    render_cards();
}
fn check_typed() {
    let typed = inp("cards-typed").value();
    let answer = { let (s, id) = (st(), deck_id()); let c = C.get(); let Some(it) = c.session.as_ref().and_then(|x| x.now.as_ref()) else { return }; deck(&s, &id).and_then(|d| d.cards.iter().find(|k| k.id == it.id)).map(|k| k.answer.clone()) };
    let Some(answer) = answer else { return };
    let m = mark(&typed, &answer);
    cm(|c| if let Some(s) = c.session.as_mut() { s.typed = typed; });
    set_phase(Phase::Checked(m.rating, m.parts));
}
fn rate_now(rating: u8) {
    let Some(session) = C.get().session.clone() else { return };
    let Some(it) = session.now.clone() else { return };
    if !matches!(session.phase, Phase::Checked(..) | Phase::Back) { return; }
    let id = deck_id();
    if let Some((prev, day)) = rate_card(&id, &it.id, rating, None) {
        cm(|c| {
            c.undo = Some(Undo { deck: id, card: it.id.clone(), prev, day, session });
            if let Some(s) = c.session.as_mut() { if rating == 1 { requeue(s, &it.id); } else { s.done += 1; } }
        });
    }
    next_card();
    render_cards();
}
fn undo_rating() {
    let Some(u) = cm(|c| c.undo.take()) else { return };
    sm(|s| {
        if let Some(c) = s.decks.iter_mut().find(|d| d.id == u.deck).and_then(|d| d.cards.iter_mut().find(|c| c.id == u.card)) { c.progress = u.prev; }
        if let Some(day) = u.day { s.card_days.retain(|d| *d != day); }
    });
    persist();
    cm(|c| c.session = Some(u.session));
    render_cards();
}
fn in_days(n: i64) -> String { if n <= 0 { "today".into() } else { count(n as usize, "day") } }
fn rating_row(c: &Card, exam: Option<&str>, suggest: Option<u8>) -> Element {
    let row = el("div").c("cards-rate").a("role", "group").a("aria-label", "How well did you know it?");
    for r in 1..=4u8 {
        add(&row, el("button").a("type", "button").c(if suggest == Some(r) { "btn primary" } else { "btn" }).k(&key(&r.to_string())).k(&el("span").t(RATINGS[r as usize - 1]).k(&el("small").t(&in_days(preview(c.progress.as_ref(), r, &today_key(), exam)))))
            .on("click", move |_| rate_now(r)));
    }
    row
}
fn highlighted(parts: &[(String, bool)]) -> Element {
    let p = el("p").c("cards-answer");
    for (t, hit) in parts { add(&p, el(if *hit { "mark" } else { "span" }).t(t)); }
    p
}
/// Numbered answer buttons. `said`: what was picked, once it has been.
fn choice_list(options: &[String], right: &str, said: Option<usize>, pick: fn(usize)) -> Element {
    let list = el("div").c("cards-choices");
    for (i, o) in options.iter().enumerate() {
        let note = if said.is_none() { "" } else if o == right { "Correct" } else if said == Some(i) { "Your answer" } else { "" };
        let b = el("button").a("type", "button").c(if said.is_none() { "btn" } else if o == right { "btn right" } else if said == Some(i) { "btn wrong" } else { "btn" })
            .k(&key(&(i + 1).to_string())).k(&el("span").c("grow").t(o)).k(&el("small").t(note)).on("click", move |_| pick(i));
        set_disabled(&b, said.is_some());
        add(&list, b);
    }
    list
}
fn study_page(body: &Element) {
    let (s, c, id) = (st(), C.get(), deck_id());
    let (Some(d), Some(x)) = (deck(&s, &id), c.session.as_ref()) else { return };
    let left = x.queue.len() + x.now.is_some() as usize;
    head(if x.learn { "Learn" } else { "Flashcards" }, &d.name);
    let undo = btn("Undo last rating", "", undo_rating).a("title", "Ctrl+Z");
    set_disabled(&undo, c.undo.is_none());
    add(body, el("div").c("cards-bar").k(&btn("End session", "", || go(Page::Deck))).k(&undo)
        .k(&el("span").c("bar").k(&el("i").s(&format!("width:{}%", if x.done + left == 0 { 100 } else { x.done * 100 / (x.done + left) })))).k(&el("span").c("label num").t(&format!("{left} to go"))));
    let face = el("div").c("block pad cards-face");
    let card = x.now.as_ref().and_then(|n| d.cards.iter().find(|k| k.id == n.id));
    let Some(k) = card.filter(|_| x.phase != Phase::Done) else {
        let topic = c.topic.clone();
        let (today, learn) = (today_key(), x.learn);
        let ahead = d.cards.iter().any(|c| in_topic(c, &topic) && c.progress.is_some() && !is_due(c, &today, d.exam_date.as_deref()));
        face.append_child(&el("p").c("cards-q").a("tabindex", "-1").a("data-focus", "").t(if x.done > 0 { "All done for now." } else { "Nothing is due right now." })).unwrap();
        face.append_child(&el("p").c("cards-p").t(&if x.done > 0 { format!("You finished {}.", count(x.done, "card")) } else { "New and due cards will appear here on their day.".into() })).unwrap();
        let row = el("div").c("cards-row").k(&btn("Back to deck", "primary", || go(Page::Deck)));
        if ahead { add(&row, btn("Review ahead", "", move || start_session(learn, true))); }
        add(&face, row);
        add(body, face);
        return;
    };
    if !k.topic.is_empty() { add(&face, el("span").c("label").t(&k.topic)); }
    let q = el("p").c("cards-q").t(&k.question);
    let q = if x.phase == Phase::Type { q } else { q.a("tabindex", "-1").a("data-focus", "") };
    add(&face, q);
    let exam = d.exam_date.as_deref();
    match &x.phase {
        Phase::Choose(v) => add(&face, choice_list(v, &k.answer, None, choose)),
        Phase::Chosen(v, n) => {
            add(&face, choice_list(v, &k.answer, Some(*n), choose));
            add(&face, el("div").c("cards-row").k(&btn("Continue", "primary", after_choice)).k(&el("span").c("label").a("role", "status").t(if v[*n] == k.answer { "Right. You will type this one soon." } else { "Not quite. You will type this one soon." })));
        }
        Phase::Type => {
            let input = el("input").a("type", "text").a("autocomplete", "off").a("autocapitalize", "off").a("spellcheck", "false").a("data-focus", "").a("value", &x.typed)
                .on("input", |_| { let v = inp("cards-typed").value(); cm(|c| if let Some(s) = c.session.as_mut() { s.typed = v; }); });
            add(&face, el("form").c("cards-gap").k(&field("Your answer", "cards-typed", input)).k(&answer_row("Check", &k.answer)).on("submit", |e| { e.prevent_default(); check_typed(); }));
        }
        Phase::Checked(r, parts) => {
            add(&face, el("div").k(&el("span").c("label").t("You wrote")).k(&el("p").c("cards-p").t(if x.typed.trim().is_empty() { "Nothing" } else { &x.typed })));
            add(&face, el("div").k(&el("span").c("label").t("Correct answer")).k(&highlighted(parts)));
            add(&face, rating_row(k, exam, Some(*r)));
            add(&face, el("p").c("note").a("role", "status").t(&format!("Suggested: {}. Press Enter to accept, or 1 to 4 to choose.", RATINGS[*r as usize - 1])));
        }
        Phase::Front => add(&face, el("div").k(&btn("Show answer", "primary", || set_phase(Phase::Back)))),
        Phase::Back => {
            toggle_class(&face, "flipped", true);
            add(&face, el("p").c("cards-answer").a("role", "status").t(&k.answer));
            add(&face, rating_row(k, exam, None));
        }
        Phase::Done => {}
    }
    if x.ahead && matches!(x.phase, Phase::Checked(..) | Phase::Back) { add(&face, el("p").c("note").t("This card is not due yet, so getting it right keeps its date.")); }
    add(body, face);
}

/* ---------- speaking an answer ---------- */
// The browser turns the speech into text (Chrome and Safari can; others show no button). Nothing is recorded or kept by Orbit.
static EAR: G<JsValue> = G::new();
/// Stop listening and drop whatever was still being worked out.
fn hush() { let ear = EAR.take(); if let Some(r) = ear { js::call(&r, "abort", &[]); } }
fn hearing(r: &JsValue) -> bool { EAR.cloned().as_ref() == Some(r) }
fn show_hearing(on: bool) {
    let (Some(b), Some(s)) = (opt_id("cards-speak"), opt_id("cards-hearing")) else { return };
    set_text(&b, if on { "Stop" } else { "Speak" });
    pressed(&b, on);
    set_text(&s, if on { "Listening" } else { "" });
}
fn answer_row(go: &str, answer: &str) -> Element {
    let row = el("div").c("cards-row").k(&el("button").a("type", "submit").c("btn primary").t(go));
    if ["SpeechRecognition", "webkitSpeechRecognition"].iter().all(|n| js::get(&win(), n).is_undefined()) { return row; }
    let answer = answer.to_string();
    row.k(&btn("Speak", "", move || listen(&answer)).a("id", "cards-speak").a("aria-pressed", "false").a("title", "Say your answer. Your browser may send the sound to its maker to turn it into text."))
        .k(&el("span").c("label").a("id", "cards-hearing").a("role", "status"))
}
fn listen(answer: &str) {
    let running = EAR.cloned();
    if let Some(r) = running { js::call(&r, "stop", &[]); return; }   // the last words still arrive, then "end"
    let name = if js::get(&win(), "SpeechRecognition").is_undefined() { "webkitSpeechRecognition" } else { "SpeechRecognition" };
    let r = js::construct(&win(), name, &[]);
    let Some(t) = r.dyn_ref::<web_sys::EventTarget>() else { return };
    js::set(&r, "lang", &js::s("en-GB"));
    js::set(&r, "interimResults", &true.into());
    let before = inp("cards-typed").value().trim().to_string();
    let (me, answer) = (r.clone(), answer.to_string());
    on(t, "result", move |e| {
        if !hearing(&me) { return; }
        let list = js::get(&e, "results");
        let n = js::get(&list, "length").as_f64().unwrap_or(0.0) as u32;
        let said: String = (0..n).map(|i| js::get(&js::get(&js::get(&list, &i.to_string()), "0"), "transcript").as_string().unwrap_or_default()).collect();
        let i = inp("cards-typed");
        i.set_value(format!("{before} {}", spoken(said.trim(), &answer)).trim());
        let _ = i.dispatch_event(&web_sys::Event::new("input").unwrap());
    });
    let me = r.clone();
    on(t, "error", move |e| {
        if !hearing(&me) { return; }
        match js::get(&e, "error").as_string().unwrap_or_default().as_str() {
            "aborted" => {}
            "no-speech" => toast("Nothing was heard. Press Speak and try again."),
            "not-allowed" => toast("Allow the microphone for Orbit in your browser, then press Speak again."),
            "audio-capture" => toast("No microphone was found."),
            "network" | "service-not-allowed" => toast("Speech does not work here. Use the microphone on your phone's keyboard, or Windows key + H on a PC."),
            _ => toast("Speech stopped working. Type your answer instead."),
        }
    });
    let me = r.clone();
    on(t, "end", move |_| {
        if !hearing(&me) { return; }
        EAR.put(None);
        show_hearing(false);
        if let Some(i) = opt_id("cards-typed") { focus(&i); }   // so Enter checks it
    });
    EAR.put(Some(r.clone()));
    show_hearing(true);
    js::call(&r, "start", &[]);
}

/* ---------- Test ---------- */
fn test_setup(body: &Element) {
    let (s, id) = (st(), deck_id());
    let Some(d) = deck(&s, &id) else { return };
    let topic = C.get().topic.clone();
    let max = d.cards.iter().filter(|c| in_topic(c, &topic)).count();
    head("Test", &d.name);
    let kinds = el("div").c("cards-row").a("role", "group").a("aria-label", "Question types");
    for (id, label) in [("quiz-choose", "Multiple choice"), ("quiz-tf", "True or false"), ("quiz-type", "Typed")] {
        let b = el("input").a("type", "checkbox").a("id", id).a("checked", "");
        add(&kinds, el("label").c("cards-check").k(&b).x(label));
    }
    add(body, el("form").c("block pad cards-gap")
        .k(&el("div").c("g-form").k(&topic_picker(d, &topic)).k(&field(&format!("Questions (up to {max})"), "quiz-n", el("input").a("type", "number").a("min", "1").a("max", &max.max(1).to_string()).a("value", &max.min(10).to_string()).a("data-focus", ""))))
        .k(&kinds).k(&el("div").c("cards-row").k(&el("button").a("type", "submit").c("btn primary").t("Start test")).k(&btn("Cancel", "", || go(Page::Deck))))
        .on("submit", |e| { e.prevent_default(); start_test(); }));
}
fn start_test() {
    let on = |id: &str| inp(id).checked();
    let kinds: Vec<usize> = [on("quiz-choose"), on("quiz-tf"), on("quiz-type")].iter().enumerate().filter(|k| *k.1).map(|k| k.0).collect();
    if kinds.is_empty() { toast("Tick at least one type of question."); return; }
    let quiz: Vec<Quiz> = {
        let (s, id) = (st(), deck_id());
        let Some(d) = deck(&s, &id) else { return };
        let topic = C.get().topic.clone();
        let mut pool: Vec<&Card> = d.cards.iter().filter(|c| in_topic(c, &topic)).collect();
        if pool.is_empty() { toast("No cards in that topic."); return; }
        shuffle(&mut pool);
        pool.truncate((num_str(&inp("quiz-n").value()).max(1.0)) as usize);
        let mut order: Vec<usize> = (0..pool.len()).map(|i| kinds[i % kinds.len()]).collect();   // an even mix of the ticked types
        shuffle(&mut order);
        pool.iter().zip(order).map(|(c, k)| {
            let (v, fair) = if k == 2 { (vec![], false) } else { choices(d, c) };
            let ask = if v.len() < 2 || (!fair && kinds.contains(&2)) { Ask::Type } else if k == 0 { Ask::Choose(v) }
                else { Ask::TrueFalse(if rand() < 0.5 { c.answer.clone() } else { v.into_iter().find(|a| *a != c.answer).unwrap_or_default() }) };
            Quiz { id: c.id.clone(), ask, given: String::new(), right: false, rating: None, prev: c.progress.clone() }
        }).collect()
    };
    cm(|c| { c.quiz = quiz; c.at = 0; });
    go(Page::Test);
}
fn test_page(body: &Element) {
    let (s, c, id) = (st(), C.get(), deck_id());
    let (Some(d), Some(q)) = (deck(&s, &id), c.quiz.get(c.at)) else { return };
    head("Test", &d.name);
    add(body, el("div").c("cards-bar").k(&btn("Leave test", "", || go(Page::Deck))).k(&el("span").c("bar").k(&el("i").s(&format!("width:{}%", c.at * 100 / c.quiz.len())))).k(&el("span").c("label num").t(&format!("Question {} of {}", c.at + 1, c.quiz.len()))));
    let face = el("div").c("block pad cards-face");
    let Some(k) = d.cards.iter().find(|k| k.id == q.id) else { return };
    let typed = matches!(q.ask, Ask::Type);
    let p = el("p").c("cards-q").t(&k.question);
    add(&face, if typed { p } else { p.a("tabindex", "-1").a("data-focus", "") });
    match &q.ask {
        Ask::Choose(v) => add(&face, choice_list(v, "", None, pick_quiz)),
        Ask::TrueFalse(a) => { add(&face, el("div").k(&el("span").c("label").t("Is this the answer?")).k(&el("p").c("cards-answer").t(a))); add(&face, choice_list(&["True".into(), "False".into()], "", None, pick_quiz)); }
        Ask::Type => add(&face, el("form").c("cards-gap").k(&field("Your answer", "cards-typed", el("input").a("type", "text").a("autocomplete", "off").a("autocapitalize", "off").a("spellcheck", "false").a("data-focus", "")))
            .k(&answer_row("Next", &k.answer)).on("submit", |e| { e.prevent_default(); answer_quiz(inp("cards-typed").value()); })),
    }
    add(body, face);
}
fn pick_quiz(n: usize) {
    let v = { let c = C.get(); match c.quiz.get(c.at).map(|q| &q.ask) { Some(Ask::Choose(v)) => v.get(n).cloned(), Some(Ask::TrueFalse(_)) => ["True", "False"].get(n).map(|s| s.to_string()), _ => None } };
    if let Some(v) = v { answer_quiz(v); }
}
fn answer_quiz(given: String) {
    let more = cm(|c| { let at = c.at; if let Some(q) = c.quiz.get_mut(at) { q.given = given; } c.at += 1; c.at < c.quiz.len() });
    if more { render_cards(); return; }
    // Finished: mark every question, then schedule the cards. Leaving early changes nothing.
    let id = deck_id();
    let n = C.get().quiz.len();
    for i in 0..n {
        let rating = {
            let (s, c) = (st(), C.get());
            let q = &c.quiz[i];
            let Some(k) = deck(&s, &id).and_then(|d| d.cards.iter().find(|k| k.id == q.id)) else { continue };
            match &q.ask {
                Ask::Type => Some(mark(&q.given, &k.answer).rating),
                ask => {
                    let right = match ask { Ask::TrueFalse(a) => (*a == k.answer) == (q.given == "True"), _ => q.given == k.answer };
                    // picking out the right answer to a card you have never studied could be luck, so it stays new
                    if !right { Some(1) } else if q.prev.is_none() { None } else { Some(3) }
                }
            }
        };
        cm(|c| { c.quiz[i].right = rating != Some(1); c.quiz[i].rating = rating; });
        if let Some(r) = rating { let q = C.get().quiz[i].id.clone(); rate_card(&id, &q, r, None); }
    }
    go(Page::TestDone);
}
fn test_done(body: &Element) {
    let (s, c, id) = (st(), C.get(), deck_id());
    let Some(d) = deck(&s, &id) else { return };
    let right = c.quiz.iter().filter(|q| q.right).count();
    head("Test results", &d.name);
    let n = c.quiz.len().max(1);
    add(body, el("div").c("block pad cards-gap").k(&el("div").c("stat").a("tabindex", "-1").a("data-focus", "").t(&format!("{right} out of {}", c.quiz.len())))
        .k(&el("p").c("cards-p").t(&format!("{}%. {}", right * 100 / n, if right == c.quiz.len() { "Every answer was right." } else { "The cards you got wrong are now due." })))
        .k(&el("div").c("cards-row").k(&btn("Back to deck", "primary", || go(Page::Deck))).k(&btn("New test", "", || go(Page::TestSetup)))));
    let ul = el("ul").c("cards-results");
    for (i, q) in c.quiz.iter().enumerate() {
        let Some(k) = d.cards.iter().find(|k| k.id == q.id) else { continue };
        let typed = matches!(q.ask, Ask::Type);
        let li = el("li").c("cards-result pad").k(&el("div").c("row-between").k(&el("strong").t(&k.question)).k(&el("span").c(if q.right { "cards-tag right" } else { "cards-tag wrong" }).t(if q.right { "Right" } else { "Wrong" })));
        if let Ask::TrueFalse(a) = &q.ask { add(&li, el("p").c("cards-p").t(&format!("Shown: {a}"))); }
        add(&li, el("p").c("cards-p").t(&format!("You {}: {}", if typed { "wrote" } else { "chose" }, if q.given.trim().is_empty() { "nothing" } else { &q.given })));
        if typed { add(&li, highlighted(&mark(&q.given, &k.answer).parts)); } else if !q.right { add(&li, el("p").c("cards-answer").t(&k.answer)); }
        if typed {   // your word beats the marking
            let seg = el("div").c("seg").a("role", "group").a("aria-label", &format!("Rating for {}", k.question));
            for r in 1..=4u8 {
                add(&seg, el("button").a("type", "button").a("aria-pressed", if q.rating == Some(r) { "true" } else { "false" }).t(RATINGS[r as usize - 1]).on("click", move |_| {
                    let (card, prev) = { let c = C.get(); (c.quiz[i].id.clone(), c.quiz[i].prev.clone()) };
                    rate_card(&deck_id(), &card, r, Some(prev));
                    cm(|c| { c.quiz[i].rating = Some(r); c.quiz[i].right = r != 1; });
                    render_cards();
                    if let Some(b) = query_all_doc("#cards-body .cards-result").get(i).and_then(|li| query_all(li, ".seg button").into_iter().nth(r as usize - 1)) { focus(&b); }
                }));
            }
            add(&li, seg);
        }
        add(&ul, li);
    }
    add(body, el("div").k(&el("h2").t("Corrections")).k(&el("div").c("block").k(&ul)));
}

/* ---------- Match ---------- */
/// Cards that can share a board: no two with the same question or the same answer.
fn match_cards<'a>(d: &'a Deck, topic: &str) -> Vec<&'a Card> {
    let (mut v, mut seen): (Vec<&Card>, std::collections::HashSet<String>) = Default::default();
    for c in d.cards.iter().filter(|c| in_topic(c, topic)) {
        let (q, a) = (format!("q{}", c.question.to_lowercase()), format!("a{}", c.answer.to_lowercase()));
        if !seen.contains(&q) && !seen.contains(&a) { seen.insert(q); seen.insert(a); v.push(c); }
    }
    v
}
fn start_match() {
    let (left, right) = {
        let (s, id) = (st(), deck_id());
        let Some(d) = deck(&s, &id) else { return };
        let mut v = match_cards(d, &C.get().topic);
        shuffle(&mut v);
        // one card at random and the ones most like it, so a pair cannot be spotted by its length
        let mut near: Vec<(f64, &Card)> = v.iter().enumerate().map(|(i, c)| (if i == 0 { -9.0 } else { apart(v[0], c, &mut rand) }, *c)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut v: Vec<&Card> = near.into_iter().map(|x| x.1).take(PAIRS).collect();
        shuffle(&mut v);
        let left: Vec<_> = v.iter().map(|c| (c.id.clone(), c.question.clone())).collect();
        shuffle(&mut v);
        (left, v.iter().map(|c| (c.id.clone(), c.answer.clone())).collect::<Vec<_>>())
    };
    if left.len() < 2 { return; }
    go(Page::Match);
    cm(|c| c.game = Some(Game { left, right, pick: [None, None], done: vec![], start: now_ms(), secs: None, best: false }));
    render_cards();
}
fn match_pick(side: usize, n: usize) {
    let id = deck_id();
    let (wrong, won) = cm(|c| {
        let Some(g) = c.game.as_mut() else { return (None, None) };
        let Some(card) = [&g.left, &g.right][side].get(n).map(|x| x.0.clone()) else { return (None, None) };
        if g.secs.is_some() || g.done.contains(&card) { return (None, None); }
        g.pick[side] = if g.pick[side] == Some(n) { None } else { Some(n) };
        let [Some(l), Some(r)] = g.pick else { return (None, None) };
        g.pick = [None, None];
        if g.left[l].0 != g.right[r].0 { return (Some((l, r)), None); }
        g.done.push(g.left[l].0.clone());
        if g.done.len() == g.left.len() { g.secs = Some((now_ms() - g.start) / 1000.0); }
        (None, g.secs.map(|s| (s, g.left.len() == PAIRS)))
    });
    if let Some((secs, full)) = won {
        let secs = jround(secs * 10.0) / 10.0;
        let best = full && { let s = st(); deck(&s, &id).is_some_and(|d| d.best_match.map_or(true, |b| secs < b)) };
        if best { with_deck(&id, |d| d.best_match = Some(secs)); persist(); }
        cm(|c| if let Some(g) = c.game.as_mut() { g.secs = Some(secs); g.best = best; });
    }
    render_cards();
    if let Some((l, r)) = wrong { for (side, n) in [(0, l), (1, r)] { if let Some(e) = opt_id(&format!("match-{side}-{n}")) { pulse(&e, "nope"); } } }
}
fn match_page(body: &Element) {
    let (s, c, id) = (st(), C.get(), deck_id());
    let (Some(d), Some(g)) = (deck(&s, &id), c.game.as_ref()) else { return };
    head("Match", &d.name);
    let best = d.best_match.map_or(String::new(), |b| format!("Best {}s", to_fixed(b, 1)));
    add(body, el("div").c("cards-bar").k(&btn("End game", "", || go(Page::Deck))).k(&el("span").c("stat-sm").a("id", "match-time").a("role", "timer").t(&match_time(g))).k(&el("span").c("label num").t(&best)).k(&el("span").c("label cards-hint").t("Press a number, then a letter, or click a pair.")));
    if g.secs.is_some() {
        add(body, el("div").c("block pad cards-face").k(&el("p").c("cards-q").a("tabindex", "-1").a("data-focus", "").t(&format!("Matched in {}.", match_time(g))))
            .k(&el("p").c("cards-p").t(if g.best { "That is your best time for this deck." } else if g.left.len() < PAIRS { "Best times need six pairs." } else { "" }))
            .k(&el("div").c("cards-row").k(&btn("Play again", "primary", start_match)).k(&btn("Back to deck", "", || go(Page::Deck)))));
        return;
    }
    let board = el("div").c("cards-match");
    for (side, list) in [&g.left, &g.right].into_iter().enumerate() {
        let col = el("div").c("block pad cards-choices").a("role", "group").a("aria-label", if side == 0 { "Questions" } else { "Answers" });
        for (n, (cid, text)) in list.iter().enumerate() {
            let k = if side == 0 { (n + 1).to_string() } else { ((b'A' + n as u8) as char).to_string() };
            let b = el("button").a("type", "button").a("id", &format!("match-{side}-{n}")).c("btn").a("aria-pressed", if g.pick[side] == Some(n) { "true" } else { "false" }).k(&key(&k)).k(&el("span").c("grow").t(text)).on("click", move |_| match_pick(side, n));
            set_disabled(&b, g.done.contains(cid));
            add(&col, b);
        }
        add(&board, col);
    }
    add(body, board);
}
fn match_time(g: &Game) -> String { format!("{}s", to_fixed(g.secs.unwrap_or_else(|| (now_ms() - g.start) / 1000.0), 1)) }

/* ---------- keyboard ---------- */
/// True when the key belonged to a card session, so the page's own shortcuts leave it alone.
fn on_key(k: &str, ctrl: bool, on_button: bool) -> bool {
    let page = C.get().page;
    if !matches!(page, Page::Study | Page::Test | Page::Match) { return false; }
    if ctrl { if k == "z" && page == Page::Study { undo_rating(); return true; } return false; }
    if on_button && (k == " " || k == "Enter") { return false; }   // the button in focus does its own job
    let digit = if k.len() == 1 { k.parse::<usize>().ok() } else { None };
    match page {
        Page::Study => {
            let Some(phase) = C.get().session.as_ref().map(|s| s.phase.clone()) else { return false };
            match (&phase, k, digit) {
                (Phase::Choose(_), _, Some(n)) if n > 0 => choose(n - 1),
                (Phase::Chosen(..), "Enter", _) => after_choice(),
                (Phase::Checked(r, _), "Enter", _) => rate_now(*r),
                (Phase::Checked(..) | Phase::Back, _, Some(n @ 1..=4)) => rate_now(n as u8),
                (Phase::Front, " " | "Enter", _) => set_phase(Phase::Back),
                (Phase::Back, " ", _) => set_phase(Phase::Front),
                (Phase::Done, "Enter", _) => go(Page::Deck),
                _ => {}
            }
        }
        Page::Test => if let Some(n) = digit.filter(|n| *n > 0) { pick_quiz(n - 1); },
        _ => {
            let over = C.get().game.as_ref().is_some_and(|g| g.secs.is_some());
            if over { if k == "Enter" { start_match(); } }
            else if let Some(n) = digit.filter(|n| *n > 0) { match_pick(0, n - 1); }
            else if k.len() == 1 { let l = k.as_bytes()[0].to_ascii_lowercase(); if (b'a'..=b'f').contains(&l) { match_pick(1, (l - b'a') as usize); return true; } }
        }
    }
    digit.is_some() || k == " " || k == "Enter"   // a stray number must not jump to another tab, nor Space start the timer
}

pub fn bind() {
    C.put(Some(Cards { page: Page::Home, deck: String::new(), topic: String::new(), search: String::new(), adding: false, editing: None, import: String::new(), session: None, undo: None, quiz: vec![], at: 0, game: None }));
    // Bound before the page's own shortcuts (shell.rs), so a key used here is marked as handled first.
    on(&doc(), "keydown", |e| {
        let k: KeyboardEvent = e.unchecked_into();
        if k.alt_key() || k.default_prevented() || st().u("view") != "cards" || query("dialog[open]").is_some() { return; }
        let tag = k.target().and_then(|t| t.dyn_into::<Element>().ok()).map(|t| t.tag_name()).unwrap_or_default();
        if k.key() == "z" && (k.ctrl_key() || k.meta_key()) && opt_id("cards-typed").is_some_and(|i| i.is_same_node(doc().active_element().as_deref())) && inp("cards-typed").value().is_empty() && C.get().page == Page::Study {
            k.prevent_default(); undo_rating(); return;   // the next card's answer box is still empty, so there is no typing to undo
        }
        if tag == "INPUT" || tag == "TEXTAREA" || tag == "SELECT" { return; }
        if k.repeat() { if k.key() == "Enter" || k.key() == " " { k.prevent_default(); } return; }   // holding Enter must not rate the next card too
        if on_key(&k.key(), k.ctrl_key() || k.meta_key(), tag == "BUTTON" || tag == "A") { k.prevent_default(); }
    });
    interval(100, || {
        let t = { let c = C.get(); c.game.as_ref().filter(|g| g.secs.is_none()).map(match_time) };
        if let (Some(t), Some(e)) = (t, opt_id("match-time")) { set_text(&e, &t); }
    });
}
