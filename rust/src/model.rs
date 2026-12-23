// What Orbit saves, in the same JSON shape as before (localStorage key study-log-v1, backups and the cloud copy), and the checks
// that keep a damaged, old or hand-edited copy from crashing the page or freezing it in an endless loop.
use crate::cards_core::{day_num, Card, Deck, Progress};
use crate::util::*;
use serde::{ser::SerializeMap, Serialize, Serializer};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub const KEY: &str = "study-log-v1";
pub const BOARDS: [&str; 8] = ["", "AQA", "Edexcel", "OCR", "WJEC Eduqas", "WJEC", "CCEA", "Other"];
pub const DAY_NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
pub const LEVELS: [&str; 5] = ["Not started", "Shaky", "Getting there", "Confident", "Nailed it"];
pub const VIEWS: [&str; 8] = ["study", "tasks", "topics", "plan", "orbit", "grades", "cards", "settings"];
pub const NEW_BOARDS: [(&str, &str); 5] = [("Geography", "AQA"), ("Business", "AQA"), ("Japanese", "Edexcel"), ("German", "Edexcel"), ("Computer Science", "Edexcel")];
const SUBJECTS: [&str; 16] = ["Maths", "Further Maths", "English Literature", "English Language", "Italian", "French", "History",
    "Design and Technology", "Computer Science", "Biology", "Physics", "Chemistry", "Geography", "Business", "Japanese", "German"];
const ACTS: [&str; 5] = ["Coursework", "Revision", "Practice questions", "Past papers", "Homework"];

/// Settings: name, default, and the range its control allows (None: any number from 0).
pub const SETTINGS: [(&str, f64, Option<(f64, f64)>); 20] = [
    ("focus", 25.0, Some((1.0, 180.0))), ("short", 5.0, Some((1.0, 60.0))), ("long", 15.0, Some((1.0, 120.0))), ("every", 4.0, Some((2.0, 12.0))),
    ("timerMinutes", 45.0, Some((1.0, 600.0))), ("staleDays", 14.0, Some((1.0, 90.0))), ("goalMinutes", 120.0, Some((5.0, 600.0))),
    ("subjectsV3", 0.0, None), ("setupDone", 0.0, None), ("colourSeq", 16.0, None),
    // the GCSE topic list and its Topics tab: on for saves from before it was optional, off on a new device until setup turns it on
    ("topicList", 1.0, Some((0.0, 1.0))),
    // custom topic lists: sections and topics people make themselves, for any subject
    ("ownTopics", 0.0, Some((0.0, 1.0))),
    // the university topic list (uni.json): year 1 biology modules
    ("uniTopics", 0.0, Some((0.0, 1.0))),
    // timetable builder: days as bits (Mon = 1), free time in minutes after midnight, block and break lengths in minutes
    ("ttDays", 127.0, Some((0.0, 127.0))), ("ttWdFrom", 1020.0, Some((0.0, 1440.0))), ("ttWdTo", 1200.0, Some((0.0, 1440.0))),
    ("ttWeFrom", 600.0, Some((0.0, 1440.0))), ("ttWeTo", 780.0, Some((0.0, 1440.0))), ("ttBlock", 45.0, Some((5.0, 240.0))), ("ttBreak", 10.0, Some((0.0, 120.0))),
];
pub const UI: [(&str, &str); 18] = [
    ("mode", "pomodoro"), ("subjectId", ""), ("activityId", ""), ("view", "study"), ("topicSubject", "Biology"), ("topicFilter", "all"), ("theme", "system"),
    ("collapsed", "0"), ("animals", "all"), ("taskList", "school"), ("volume", "40"), ("gradeSubject", "all"), ("palette", "night"), ("look", "swiss"),
    ("subjectsV2", "0"), ("planView", "grid"), ("ttSkip", ""), ("progress", "time"),
];

pub fn ser_num<S: Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
    if v.is_finite() && v.fract() == 0.0 && v.abs() < 9.0e15 { s.serialize_i64(*v as i64) } else { s.serialize_f64(*v) }
}
pub fn ser_opt<S: Serializer>(v: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
    match v { Some(x) => ser_num(x, s), None => s.serialize_none() }
}
struct Num(f64);
impl Serialize for Num { fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { ser_num(&self.0, s) } }

pub type Extra = Map<String, Value>;
pub trait HasId { fn id(&self) -> &str; }
macro_rules! has_id { ($($t:ty),*) => { $(impl HasId for $t { fn id(&self) -> &str { &self.id } })* } }

#[derive(Clone, Serialize, Default, Debug)]
pub struct Subject { pub id: String, pub name: String, #[serde(serialize_with = "ser_num")] pub c: f64, pub board: String, #[serde(flatten)] pub extra: Extra }
#[derive(Clone, Serialize, Default, Debug)]
pub struct Activity { pub id: String, pub name: String, #[serde(flatten)] pub extra: Extra }
#[derive(Clone, Serialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Task { pub id: String, pub text: String, pub done: bool, pub subject_id: String, #[serde(flatten)] pub extra: Extra }
#[derive(Clone, Serialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Session { pub id: String, pub subject_id: String, pub activity_id: String, pub at: String, #[serde(serialize_with = "ser_num")] pub seconds: f64, #[serde(flatten)] pub extra: Extra }
#[derive(Clone, Serialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Grade {
    pub id: String, pub subject_id: String, pub kind: String, pub title: String, pub date: String, pub grade: i64,
    #[serde(serialize_with = "ser_opt")] pub marks: Option<f64>, #[serde(serialize_with = "ser_opt")] pub out_of: Option<f64>, #[serde(flatten)] pub extra: Extra,
}
#[derive(Clone, Serialize, Default, Debug)]
pub struct Topic { pub id: String, pub code: String, pub title: String, pub level: i64, pub revised: Option<String>, #[serde(flatten)] pub extra: Extra }
#[derive(Clone, Serialize, Default, Debug)]
pub struct Module { pub id: String, pub subject: String, pub code: String, pub title: String, pub topics: Vec<Topic>, #[serde(flatten)] pub extra: Extra }
#[derive(Clone, Serialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Slot {
    pub id: String, pub day: i64, #[serde(skip_serializing_if = "Option::is_none")] pub start: Option<i64>, pub mins: i64,
    pub subject_id: String, pub text: String, pub topic_id: String, pub done_week: String,
    #[serde(skip_serializing_if = "Option::is_none")] pub gen: Option<i64>, #[serde(flatten)] pub extra: Extra,
}
#[derive(Clone, Serialize, Default, Debug)]
pub struct Habit { pub id: String, pub name: String, pub days: Vec<i64>, pub done: Vec<String>, #[serde(flatten)] pub extra: Extra }
has_id!(Subject, Activity, Task, Session, Grade, Topic, Module, Slot, Habit, Deck, Card);

impl Slot {
    pub fn timed(&self) -> bool { matches!(self.start, Some(s) if (0..1440).contains(&s)) }
    pub fn st(&self) -> i64 { self.start.unwrap_or(0) }
    pub fn end(&self) -> i64 { self.st() + self.mins }
}

#[derive(Clone, Debug)]
pub struct Settings(pub BTreeMap<String, f64>);
impl Serialize for Settings {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        // keys in the order the JS app writes them, so saved and synced JSON is byte-for-byte the same
        let mut m = s.serialize_map(Some(self.0.len()))?;
        for (k, _, _) in SETTINGS { if let Some(v) = self.0.get(k) { m.serialize_entry(k, &Num(*v))?; } }
        for (k, v) in &self.0 { if !SETTINGS.iter().any(|x| x.0 == k) { m.serialize_entry(k, &Num(*v))?; } }
        m.end()
    }
}
impl Settings {
    pub fn get(&self, k: &str) -> f64 { self.0.get(k).copied().unwrap_or_else(|| SETTINGS.iter().find(|x| x.0 == k).map(|x| x.1).unwrap_or(0.0)) }
    pub fn i(&self, k: &str) -> i64 { self.get(k) as i64 }
    pub fn set(&mut self, k: &str, v: f64) { self.0.insert(k.to_string(), v); }
}
#[derive(Clone, Debug)]
pub struct Ui(pub BTreeMap<String, String>);
impl Serialize for Ui {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(Some(self.0.len()))?;
        for (k, _) in UI { if let Some(v) = self.0.get(k) { m.serialize_entry(k, v)?; } }
        for (k, v) in &self.0 { if !UI.iter().any(|x| x.0 == k) { m.serialize_entry(k, v)?; } }
        m.end()
    }
}
impl Ui {
    pub fn get(&self, k: &str) -> &str { self.0.get(k).map(|s| s.as_str()).unwrap_or("") }
    pub fn set(&mut self, k: &str, v: &str) { self.0.insert(k.to_string(), v.to_string()); }
}
#[derive(Clone, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Timer {
    pub mode: String, pub phase: String, pub running: bool,
    #[serde(serialize_with = "ser_num")] pub started_at: f64, #[serde(serialize_with = "ser_num")] pub elapsed_ms: f64,
    #[serde(serialize_with = "ser_num")] pub target_sec: f64, #[serde(serialize_with = "ser_num")] pub cycle: f64,
}

#[derive(Clone, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub subjects: Vec<Subject>, pub activities: Vec<Activity>, pub tasks: Vec<Task>, pub chores: Vec<Task>, pub grades: Vec<Grade>,
    pub targets: BTreeMap<String, i64>, pub sessions: Vec<Session>, pub modules: Vec<Module>, pub plan: Vec<Slot>, pub habits: Vec<Habit>,
    pub decks: Vec<Deck>, pub card_days: Vec<String>, pub settings: Settings, pub ui: Ui, pub timer: Timer,
}
/// What backups and the cloud copy hold: everything but the page's own place (ui) and the running timer.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Data<'a> {
    subjects: &'a Vec<Subject>, activities: &'a Vec<Activity>, tasks: &'a Vec<Task>, chores: &'a Vec<Task>, grades: &'a Vec<Grade>,
    targets: &'a BTreeMap<String, i64>, sessions: &'a Vec<Session>, modules: &'a Vec<Module>, plan: &'a Vec<Slot>, habits: &'a Vec<Habit>,
    decks: &'a Vec<Deck>, card_days: &'a Vec<String>, settings: &'a Settings,
}
impl State {
    pub fn data(&self) -> Data<'_> {
        Data { subjects: &self.subjects, activities: &self.activities, tasks: &self.tasks, chores: &self.chores, grades: &self.grades, targets: &self.targets,
            sessions: &self.sessions, modules: &self.modules, plan: &self.plan, habits: &self.habits, decks: &self.decks, card_days: &self.card_days, settings: &self.settings }
    }
    pub fn n(&self, k: &str) -> f64 { self.settings.get(k) }
    pub fn u(&self, k: &str) -> &str { self.ui.get(k) }
    pub fn subject(&self, id: &str) -> Option<&Subject> { self.subjects.iter().find(|s| s.id == id) }
    pub fn activity(&self, id: &str) -> Option<&Activity> { self.activities.iter().find(|s| s.id == id) }
    pub fn list(&self, key: &str) -> &Vec<Task> { if key == "chores" { &self.chores } else { &self.tasks } }
    pub fn list_mut(&mut self, key: &str) -> &mut Vec<Task> { if key == "chores" { &mut self.chores } else { &mut self.tasks } }
}

/* ---------- topic lists (data from the old app, unchanged) ---------- */
pub struct Seed { pub modules: Vec<Module>, pub spec: BTreeMap<String, String>, pub retired: Vec<String> }
thread_local! { static SEED: Seed = load_seed(); }
fn load_seed() -> Seed {
    let v: Value = serde_json::from_str(include_str!("seed.json")).unwrap();
    let modules = recs(v.get("mods"), |m, _| module_from(m));
    let spec = v["SPEC_NOTE"].as_object().unwrap().iter().map(|(k, x)| (k.clone(), x.as_str().unwrap_or("").to_string())).collect();
    let strs = |k: &str| -> Vec<String> { v[k].as_array().unwrap().iter().map(|x| x.as_str().unwrap_or("").to_string()).collect() };
    Seed { modules, spec, retired: strs("RETIRED") }
}
pub fn seed_modules() -> Vec<Module> { SEED.with(|s| s.modules.clone()) }
/// The university topic list: modules marked "uni", kept apart from the GCSE seed so only people who turn it on get them.
pub fn uni_modules() -> Vec<Module> { let v: Value = serde_json::from_str(include_str!("uni.json")).unwrap(); recs(v.get("mods"), |m, _| module_from(m)) }
pub fn uni_note() -> String { let v: Value = serde_json::from_str(include_str!("uni.json")).unwrap(); v["note"].as_str().unwrap_or("").to_string() }
/// Put any missing university modules on the list (by id, so ratings already saved stay).
pub fn add_uni_modules(st: &mut State) { for m in uni_modules() { if !st.modules.iter().any(|x| x.id == m.id) { st.modules.push(m); } } }
/// Turning the university list on also puts its subjects on the subject list.
pub fn add_uni(st: &mut State) {
    add_uni_modules(st);
    let mut names: Vec<String> = vec![];
    for m in uni_modules() { if !names.contains(&m.subject) { names.push(m.subject); } }
    for n in names {
        if st.subjects.iter().any(|x| x.name.to_lowercase() == n.to_lowercase()) { continue; }
        let c = st.n("colourSeq");
        st.subjects.push(Subject { id: uid(), name: n, c: c % 6.0, board: String::new(), extra: Extra::new() });
        st.settings.set("colourSeq", c + 1.0);
    }
}
pub fn spec_note(subject: &str) -> String { SEED.with(|s| s.spec.get(subject).cloned().unwrap_or_default()) }

pub fn new_timer(mode: &str, st: &Settings) -> Timer {
    Timer { mode: mode.into(), phase: "focus".into(), running: false, started_at: 0.0, elapsed_ms: 0.0, target_sec: target_for(mode, "focus", st), cycle: 0.0 }
}
pub fn target_for(mode: &str, phase: &str, st: &Settings) -> f64 {
    if mode == "stopwatch" { return 0.0; }
    if mode == "timer" { return st.get("timerMinutes").max(1.0) * 60.0; }
    let m = match phase { "focus" => st.get("focus"), "short" => st.get("short"), _ => st.get("long") };
    m.max(1.0) * 60.0
}

pub fn defaults() -> State {
    let subjects = SUBJECTS.iter().enumerate().map(|(i, n)| Subject {
        id: uid(), name: n.to_string(), c: (i % 6) as f64,
        board: if ["Biology", "Chemistry", "Physics"].contains(n) { "OCR".into() } else { NEW_BOARDS.iter().find(|b| b.0 == *n).map(|b| b.1).unwrap_or("").into() },
        extra: Extra::new(),
    }).collect();
    let settings = Settings(SETTINGS.iter().map(|(k, d, _)| (k.to_string(), *d)).collect());
    let ui = Ui(UI.iter().map(|(k, d)| (k.to_string(), d.to_string())).collect());
    let timer = new_timer("pomodoro", &settings);
    State {
        subjects, activities: ACTS.iter().map(|n| Activity { id: uid(), name: n.to_string(), extra: Extra::new() }).collect(),
        tasks: vec![], chores: vec![], grades: vec![], targets: BTreeMap::new(), sessions: vec![], modules: seed_modules(), plan: vec![], habits: vec![], decks: vec![], card_days: vec![],
        settings, ui, timer,
    }
}

/* ---------- reading JSON with the old app's rules ---------- */
type Obj = Map<String, Value>;
fn sv(v: Option<&Value>) -> String { v.and_then(|x| x.as_str()).unwrap_or("").to_string() }
fn or(s: String, d: &str) -> String { if s.is_empty() { d.to_string() } else { s } }
fn numv(v: Option<&Value>, lo: f64, hi: f64, d: f64) -> f64 { match v.and_then(|x| x.as_f64()) { Some(x) if x.is_finite() => x.max(lo).min(hi), _ => d } }
fn finite(v: Option<&Value>) -> Option<f64> { v.and_then(|x| x.as_f64()).filter(|x| x.is_finite()) }
fn extra(m: &Obj, known: &[&str]) -> Extra {
    m.iter().filter(|(k, _)| !known.contains(&k.as_str()) && k.as_str() != "__proto__").map(|(k, v)| (k.clone(), v.clone())).collect()
}
/// Keep only objects with a non-empty string id that the fixer accepts. The fixer gets the index in the original list.
fn recs<T>(v: Option<&Value>, mut f: impl FnMut(&Obj, usize) -> Option<T>) -> Vec<T> {
    let Some(a) = v.and_then(|x| x.as_array()) else { return vec![] };
    a.iter().enumerate().filter_map(|(i, x)| {
        let m = x.as_object()?;
        match m.get("id") { Some(Value::String(s)) if !s.is_empty() => f(m, i), _ => None }
    }).collect()
}
pub fn clamp_mins(v: f64) -> i64 {
    let r = jround(v);
    let r = if r == 0.0 || r.is_nan() { 30.0 } else { r };
    r.min(240.0).max(5.0) as i64
}
fn topic_from(t: &Obj) -> Option<Topic> {
    Some(Topic {
        id: sv(t.get("id")), code: sv(t.get("code")), title: sv(t.get("title")), level: jround(numv(t.get("level"), 0.0, 4.0, 0.0)) as i64,
        revised: t.get("revised").and_then(|x| x.as_str()).map(String::from), extra: extra(t, &["id", "code", "title", "level", "revised"]),
    })
}
fn module_from(m: &Obj) -> Option<Module> {
    Some(Module {
        id: sv(m.get("id")), subject: sv(m.get("subject")), code: sv(m.get("code")), title: sv(m.get("title")),
        topics: recs(m.get("topics"), |t, _| topic_from(t)), extra: extra(m, &["id", "subject", "code", "title", "topics"]),
    })
}
fn task_from(t: &Obj) -> Option<Task> {
    Some(Task { id: sv(t.get("id")), text: sv(t.get("text")), done: truthy(t.get("done")), subject_id: sv(t.get("subjectId")), extra: extra(t, &["id", "text", "done", "subjectId"]) })
}

fn day_of(v: Option<&Value>) -> Option<String> { v.and_then(|x| x.as_str()).filter(|d| day_num(d).is_some()).map(String::from) }
fn progress_from(v: Option<&Value>) -> Option<Progress> {
    let p = v?.as_object()?;
    let n = |k: &str| numv(p.get(k), 0.0, 36500.0, 0.0) as i64;
    let reviewed = day_of(p.get("reviewed"))?;
    Some(Progress { introduced: day_of(p.get("introduced")).unwrap_or_else(|| reviewed.clone()), reviewed, interval: n("interval"), ease: numv(p.get("ease"), 1.3, 10.0, 2.5), reps: n("reps"), fails: n("fails") })
}
fn deck_from(d: &Obj) -> Option<Deck> {
    Some(Deck {
        id: sv(d.get("id")), name: or(sv(d.get("name")), "Deck"), exam_date: day_of(d.get("examDate")), new_per_day: numv(d.get("newPerDay"), 0.0, 999.0, 10.0) as i64,
        cards: recs(d.get("cards"), |c, _| Some(Card { id: sv(c.get("id")), question: sv(c.get("question")), answer: sv(c.get("answer")), topic: sv(c.get("topic")), progress: progress_from(c.get("progress")) })),
        best_match: finite(d.get("bestMatch")).filter(|b| *b > 0.0), extra: extra(d, &["id", "name", "examDate", "newPerDay", "cards", "bestMatch"]),
    })
}

/// Build a clean state from a JSON object that has every top-level key (defaults overlaid with what was loaded).
pub fn sanitise(v: &Value) -> State {
    let so = v.get("settings").and_then(|x| x.as_object()).cloned().unwrap_or_default();
    let mut settings = Settings(BTreeMap::new());
    for (k, d, _) in SETTINGS.iter() { if !so.contains_key(*k) { settings.set(k, *d); } }
    for (k, x) in so.iter() {
        if k == "__proto__" { continue; }
        let r = SETTINGS.iter().find(|s| s.0 == k).and_then(|s| s.2.map(|(lo, hi)| (lo, hi, s.1)));
        settings.set(k, match r { Some((lo, hi, d)) => jround(numv(Some(x), lo, hi, d)), None => numv(Some(x), 0.0, 1e9, 0.0) });
    }
    let uo = v.get("ui").and_then(|x| x.as_object());
    let ui = Ui(UI.iter().map(|(k, d)| (k.to_string(), uo.and_then(|o| o.get(*k)).and_then(|x| x.as_str()).unwrap_or(d).to_string())).collect());

    let subjects = recs(v.get("subjects"), |s, i| Some(Subject {
        id: sv(s.get("id")), name: or(sv(s.get("name")), "Subject"), board: sv(s.get("board")),
        c: match finite(s.get("c")) { Some(c) if c >= 0.0 => c, _ => (i % 6) as f64 }, extra: extra(s, &["id", "name", "c", "board"]),
    }));
    let activities = recs(v.get("activities"), |a, _| Some(Activity { id: sv(a.get("id")), name: or(sv(a.get("name")), "Activity"), extra: extra(a, &["id", "name"]) }));
    let tasks = recs(v.get("tasks"), |t, _| task_from(t));
    let chores = recs(v.get("chores"), |t, _| task_from(t));
    let sessions = recs(v.get("sessions"), |x, _| {
        let at = x.get("at").and_then(|a| a.as_str())?;
        if js_sys::Date::parse(at).is_nan() { return None; }
        Some(Session {
            id: sv(x.get("id")), seconds: numv(x.get("seconds"), 0.0, 604800.0, 0.0), subject_id: sv(x.get("subjectId")), activity_id: sv(x.get("activityId")),
            at: at.to_string(), extra: extra(x, &["id", "seconds", "subjectId", "activityId", "at"]),
        })
    });
    let grades = recs(v.get("grades"), |g, _| {
        let (mk, ot) = (finite(g.get("marks")), finite(g.get("outOf")));
        let ok = mk.is_some() && matches!(ot, Some(o) if o > 0.0);
        Some(Grade {
            id: sv(g.get("id")), subject_id: sv(g.get("subjectId")), kind: or(sv(g.get("kind")), "Test"), title: sv(g.get("title")), date: sv(g.get("date")),
            grade: jround(numv(g.get("grade"), 0.0, 9.0, 0.0)) as i64, marks: if ok { mk } else { None }, out_of: if ok { ot } else { None },
            extra: extra(g, &["id", "subjectId", "kind", "title", "date", "grade", "marks", "outOf"]),
        })
    });
    let modules = recs(v.get("modules"), |m, _| module_from(m));
    let plan = recs(v.get("plan"), |p, _| {
        let start = finite(p.get("start")).filter(|s| *s >= 0.0 && *s < 1440.0).map(|s| jround(s) as i64);
        Some(Slot {
            id: sv(p.get("id")), day: jround(numv(p.get("day"), 0.0, 6.0, 0.0)) as i64, mins: clamp_mins(js_number(p.get("mins"))), start,
            subject_id: sv(p.get("subjectId")), text: sv(p.get("text")), topic_id: sv(p.get("topicId")), done_week: sv(p.get("doneWeek")),
            gen: if truthy(p.get("gen")) { Some(1) } else { None },
            extra: extra(p, &["id", "day", "mins", "start", "subjectId", "text", "topicId", "doneWeek", "gen"]),
        })
    });
    let habits = recs(v.get("habits"), |h, _| {
        let name = sv(h.get("name"));
        if name.is_empty() { return None; }
        let days = h.get("days").and_then(|d| d.as_array()).map(|a| a.iter().filter_map(|d| d.as_f64()).filter(|d| *d >= 0.0 && *d <= 6.0 && *d == d.round()).map(|d| d as i64).collect()).unwrap_or_default();
        let done = h.get("done").and_then(|d| d.as_array()).map(|a| a.iter().filter_map(|d| d.as_str().map(String::from)).collect()).unwrap_or_default();
        Some(Habit { id: sv(h.get("id")), name, days, done, extra: extra(h, &["id", "name", "days", "done"]) })
    });
    let decks = recs(v.get("decks"), |d, _| deck_from(d));
    let card_days = v.get("cardDays").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|d| day_of(Some(d))).collect()).unwrap_or_default();
    let mut targets = BTreeMap::new();
    if let Some(o) = v.get("targets").and_then(|x| x.as_object()) {
        for (k, x) in o { if let Some(n) = x.as_f64() { if k != "__proto__" && (1.0..=9.0).contains(&n) { targets.insert(k.clone(), jround(n) as i64); } } }
    }
    let mut ui = ui;
    let mode = if ["pomodoro", "timer", "stopwatch"].contains(&ui.get("mode")) { ui.get("mode").to_string() } else { "pomodoro".into() };
    let timer = v.get("timer").and_then(|t| t.as_object()).and_then(|t| {
        let mode = t.get("mode")?.as_str().filter(|m| ["pomodoro", "timer", "stopwatch"].contains(m))?;
        let phase = t.get("phase")?.as_str().filter(|m| ["focus", "short", "long"].contains(m))?;
        let n = |k: &str| finite(t.get(k)).filter(|x| *x >= 0.0);
        Some(Timer { mode: mode.into(), phase: phase.into(), running: truthy(t.get("running")), started_at: n("startedAt")?, elapsed_ms: n("elapsedMs")?, target_sec: n("targetSec")?, cycle: n("cycle")? })
    }).unwrap_or_else(|| new_timer(&mode, &settings));
    ui.set("mode", &timer.mode.clone());
    State { subjects, activities, tasks, chores, grades, targets, sessions, modules, plan, habits, decks, card_days, settings, ui, timer }
}

/// Saves from before a subject's list existed get it added (ratings already saved are left alone); the first, unofficial lists are
/// dropped when nothing in them was rated; and, once, the subjects added in Nov 2026 are put on the list with their boards.
pub fn normalise(st: &mut State) {
    // looks that were removed open as Minimal
    if matches!(st.u("look"), "chrome" | "book" | "studio" | "ascii" | "aero") { st.ui.set("look", "minimal"); }
    if st.n("uniTopics") != 0.0 { add_uni_modules(st); }   // e.g. a cloud copy that has the option but not the lists
    SEED.with(|seed| {
        st.modules.retain(|m| !seed.retired.contains(&m.id) || m.topics.iter().any(|t| t.level > 0 || t.revised.as_deref().map(|r| !r.is_empty()).unwrap_or(false)));
        let have: std::collections::HashSet<String> = st.modules.iter().map(|m| m.id.clone()).collect();
        for m in &seed.modules { if !have.contains(&m.id) { st.modules.push(m.clone()); } }
    });
    if st.n("subjectsV3") == 0.0 {
        for (n, b) in NEW_BOARDS {
            match st.subjects.iter_mut().find(|x| x.name == n) {
                None => { let c = st.n("colourSeq"); st.subjects.push(Subject { id: uid(), name: n.into(), c: c % 6.0, board: b.into(), extra: Extra::new() }); st.settings.set("colourSeq", c + 1.0); }
                Some(h) => if h.board.is_empty() { h.board = b.into(); },
            }
        }
        st.settings.set("subjectsV3", 1.0);
    }
}

const LIST_KEYS: [&str; 11] = ["subjects", "activities", "tasks", "chores", "grades", "sessions", "modules", "plan", "habits", "decks", "cardDays"];
fn is_plain_obj(v: Option<&Value>) -> bool { matches!(v, Some(Value::Object(_))) }
fn copy_numbers(base: &mut Value, d: &Value) {
    if !truthy(d.get("settings")) { return; }
    let keys: Vec<String> = base["settings"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    for k in keys { if let Some(x) = d["settings"].get(&k).filter(|x| x.is_number()) { base["settings"][&k] = x.clone(); } }
}

/// The page's saved copy, read as the old app did.
pub fn load(raw: Option<String>) -> State {
    let mut base = serde_json::to_value(defaults()).unwrap();
    let saved = raw.and_then(|r| serde_json::from_str::<Value>(&r).ok()).filter(|d| d.is_object());
    if saved.is_none() { base["settings"]["topicList"] = Value::from(0); }
    if let Some(d) = saved {
        for k in LIST_KEYS { if d.get(k).map(|x| x.is_array()).unwrap_or(false) { base[k] = d[k].clone(); } }
        copy_numbers(&mut base, &d);
        if truthy(d.get("ui")) {
            for (k, _) in UI.iter() { if let Some(x) = d["ui"].get(*k).filter(|x| x.is_string()) { base["ui"][*k] = x.clone(); } }
        }
        if matches!(d.get("timer"), Some(Value::Object(_)) | Some(Value::Array(_))) { base["timer"] = d["timer"].clone(); }
        if is_plain_obj(d.get("targets")) { base["targets"] = d["targets"].clone(); }
    }
    let mut st = sanitise(&base);
    // Stats became the Study time half of Progress
    if st.u("view") == "stats" { st.ui.set("view", "grades"); st.ui.set("progress", "time"); }
    if !VIEWS.contains(&st.u("view")) { st.ui.set("view", "study"); }
    // One-time: make sure the three subjects added later are on the list (older saves lack them).
    if st.u("subjectsV2") != "1" {
        for n in ["Further Maths", "Italian", "Design and Technology"] {
            if !st.subjects.iter().any(|s| s.name == n) {
                let c = st.n("colourSeq");
                st.subjects.push(Subject { id: uid(), name: n.into(), c: c % 6.0, board: String::new(), extra: Extra::new() });
                st.settings.set("colourSeq", c + 1.0);
            }
        }
        st.ui.set("subjectsV2", "1");
    }
    normalise(&mut st);
    st
}

/// A backup file. Err when it is not shaped like an Orbit backup; Ok gives the new state and the counts for the message.
pub fn import(cur: &State, d: &Value) -> Result<(State, usize, usize), ()> {
    let arr = |k: &str| d.get(k).and_then(|x| x.as_array());
    let sessions_ok = arr("sessions").map(|a| a.iter().all(|s| s.get("id").map(|x| x.is_string()).unwrap_or(false) && s.get("at").map(|x| x.is_string()).unwrap_or(false) && s.get("seconds").map(|x| x.is_number()).unwrap_or(false))).unwrap_or(false);
    let modules_ok = !truthy(d.get("modules")) || arr("modules").map(|a| a.iter().all(|m| truthy(Some(m)) && m.get("topics").map(|t| t.is_array()).unwrap_or(false))).unwrap_or(false);
    if !(d.is_object() && arr("subjects").is_some() && arr("activities").is_some() && arr("tasks").is_some() && sessions_ok && modules_ok) { return Err(()); }
    let mut base = serde_json::to_value(cur).unwrap();
    for k in ["subjects", "activities", "tasks", "sessions"] { base[k] = d[k].clone(); }
    for k in ["chores", "grades", "plan", "habits"] { base[k] = arr(k).map(|a| Value::Array(a.clone())).unwrap_or(Value::Array(vec![])); }
    for k in ["decks", "cardDays"] { if let Some(a) = arr(k) { base[k] = Value::Array(a.clone()); } }   // a backup from before flashcards leaves them alone
    base["targets"] = if is_plain_obj(d.get("targets")) { d["targets"].clone() } else { Value::Object(Map::new()) };
    if truthy(d.get("modules")) { base["modules"] = d["modules"].clone(); }
    copy_numbers(&mut base, d);
    let mut st = sanitise(&base);
    st.timer = cur.timer.clone();
    normalise(&mut st);
    Ok((st, arr("sessions").map(|a| a.len()).unwrap_or(0), arr("tasks").map(|a| a.len()).unwrap_or(0)))
}

/// What the cloud fetched for this account, merged in as the old app did.
pub fn apply(cur: &State, d: &Value) -> State {
    let was_done = cur.n("setupDone");
    let mut base = serde_json::to_value(cur).unwrap();
    for k in LIST_KEYS { if d.get(k).map(|x| x.is_array()).unwrap_or(false) { base[k] = d[k].clone(); } }
    if is_plain_obj(d.get("targets")) { base["targets"] = d["targets"].clone(); }
    copy_numbers(&mut base, d);
    // an older cloud copy: run the new-subjects step on it too
    if !d.get("settings").map(|s| s.get("subjectsV3").map(|x| x.is_number()).unwrap_or(false)).unwrap_or(false) { base["settings"]["subjectsV3"] = Value::from(0); }
    // a cloud copy from before the topic list was optional: that account had it
    if !d.get("settings").map(|s| s.get("topicList").map(|x| x.is_number()).unwrap_or(false)).unwrap_or(false) { base["settings"]["topicList"] = Value::from(1); }
    // never let an older or unfinished cloud copy switch the guide back on
    let now_done = base["settings"]["setupDone"].as_f64().unwrap_or(0.0);
    if was_done > now_done { base["settings"]["setupDone"] = serde_json::to_value(Num(was_done)).unwrap(); }
    let mut st = sanitise(&base);
    st.timer = cur.timer.clone();
    st.ui = cur.ui.clone();
    normalise(&mut st);
    st
}
