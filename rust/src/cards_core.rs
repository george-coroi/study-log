// Flashcards without the page: when a card is next due, how a typed answer is marked, and reading and writing card files.
// Nothing here touches the browser, so `cargo test` checks it directly.
use serde::Serialize;

#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct Progress {
    pub introduced: String, pub reviewed: String,
    /// Days from `reviewed` until the next review. 0: due the same day.
    pub interval: i64,
    pub ease: f64,
    /// Right answers in a row.
    pub reps: i64,
    /// Times rated Again, ever. Two or more makes a card "Tricky".
    pub fails: i64,
}
#[derive(Clone, Serialize, Debug, PartialEq)]
pub struct Card {
    pub id: String, pub question: String, pub answer: String, pub topic: String,
    /// None until the card is first rated.
    #[serde(skip_serializing_if = "Option::is_none")] pub progress: Option<Progress>,
}
#[derive(Clone, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Deck {
    pub id: String, pub name: String, pub exam_date: Option<String>, pub new_per_day: i64, pub cards: Vec<Card>,
    /// Fastest Match game, in seconds.
    pub best_match: Option<f64>,
    #[serde(flatten)] pub extra: serde_json::Map<String, serde_json::Value>,
}

/* ---------- days: "2026-12-23", counted as whole days so clock changes cannot matter ---------- */
pub fn day_num(k: &str) -> Option<i64> {
    let b = k.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' { return None; }
    let n = |r: std::ops::Range<usize>| k.get(r).filter(|s| s.bytes().all(|c| c.is_ascii_digit())).and_then(|s| s.parse::<i64>().ok());
    let (y, m, d) = (n(0..4)?, n(5..7)?, n(8..10)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) { return None; }
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    Some(era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy)
}
fn between(from: &str, to: &str) -> i64 { day_num(to).unwrap_or(0) - day_num(from).unwrap_or(0) }

/* ---------- scheduler (SM-2 style) ---------- */
/// Half the days left before the exam. At least 1, or a card would stay due all day however well it went.
fn cap(interval: i64, from: &str, exam: Option<&str>) -> i64 {
    match exam.map(|e| between(from, e)) { Some(left) if left > 0 => interval.min((left / 2).max(1)), _ => interval }
}
/// Days until the card is due; 0 or less means now. Worked out when asked, so moving the exam date reschedules cards already studied.
pub fn due_in(p: &Progress, today: &str, exam: Option<&str>) -> i64 { cap(p.interval, &p.reviewed, exam) - between(&p.reviewed, today) }
pub fn is_due(c: &Card, today: &str, exam: Option<&str>) -> bool { c.progress.as_ref().is_some_and(|p| due_in(p, today, exam) <= 0) }
pub fn is_tricky(c: &Card) -> bool { c.progress.as_ref().is_some_and(|p| p.fails >= 2) }

fn next_interval(p: Option<&Progress>, rating: u8) -> i64 {
    if rating == 1 { return 0; }
    let Some(p) = p.filter(|p| p.reps > 0) else { return if rating == 4 { 4 } else { 1 } };
    if p.reps == 1 { return p.interval.max(match rating { 2 => 3, 3 => 6, _ => 8 }); }
    let i = p.interval as f64;
    let hard = (p.interval + 1).max((i * 1.2).round() as i64);
    let good = (hard + 1).max((i * p.ease).round() as i64);
    match rating { 2 => hard, 3 => good, _ => (good + 1).max((i * p.ease * 1.3).round() as i64) }
}
/// Rating: 1 Again, 2 Hard, 3 Good, 4 Easy.
pub fn rate(p: Option<&Progress>, rating: u8, today: &str, exam: Option<&str>) -> Progress {
    // right on an early review: the schedule must not move
    if let Some(p) = p { if rating != 1 && due_in(p, today, exam) > 0 { return p.clone(); } }
    let ease = p.map_or(2.5, |p| p.ease) + match rating { 1 => -0.2, 2 => -0.15, 3 => 0.0, _ => 0.15 };
    Progress {
        introduced: p.map_or(today, |p| &p.introduced).to_string(), reviewed: today.to_string(),
        interval: cap(next_interval(p, rating), today, exam), ease: ((ease * 100.0).round() / 100.0).max(1.3),
        reps: if rating == 1 { 0 } else { p.map_or(0, |p| p.reps) + 1 }, fails: p.map_or(0, |p| p.fails) + (rating == 1) as i64,
    }
}
/// Days until the card would next be due, for the label on each rating button.
pub fn preview(p: Option<&Progress>, rating: u8, today: &str, exam: Option<&str>) -> i64 { due_in(&rate(p, rating, today, exam), today, exam) }

/// How many more new cards to bring in today. With an exam ahead this replaces the deck's own daily number.
pub fn new_left(d: &Deck, today: &str) -> usize {
    let unseen = d.cards.iter().filter(|c| c.progress.is_none()).count() as i64;
    let done = d.cards.iter().filter(|c| c.progress.as_ref().is_some_and(|p| p.introduced == today)).count() as i64;
    let left = d.exam_date.as_deref().map_or(0, |e| between(today, e));
    let quota = if left > 0 { let days = (left - 1).max(1); (unseen + done + days - 1) / days } else { d.new_per_day };   // days up to and including two before the exam
    (quota - done).clamp(0, unseen) as usize
}
/// Days in a row with at least one card rated. Today does not break it until the day ends.
pub fn streak(days: &[String], today: &str) -> i64 {
    let set: std::collections::HashSet<i64> = days.iter().filter_map(|d| day_num(d)).collect();
    let Some(t) = day_num(today) else { return 0 };
    let mut at = if set.contains(&t) { t } else { t - 1 };
    let mut n = 0;
    while set.contains(&at) { n += 1; at -= 1; }
    n
}

/* ---------- marking typed answers ---------- */
pub struct Marked {
    /// The rating to suggest: 1 Again, 2 Hard, 3 Good.
    pub rating: u8,
    /// The correct answer cut into pieces, in order; true where the typed answer matched.
    pub parts: Vec<(String, bool)>,
}
const FILLER: &str = " a an the and or of to in on at by for from with as is are was were be been being it its this that these those they them their there \
he she his her you your we our i so such than then which who whose what when where how if but do does did can could may might must will \
would should has have had use used uses using give gives giving given any just very also into about each because ";
fn filler(w: &str) -> bool { FILLER.contains(&format!(" {w} ")) }

// shortcut: only the raised and lowered digits (and raised n) are turned into plain ones, add more symbols here if cards need them
fn plain(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c {
        '‘' | '’' => '\'', '−' | '–' | '—' => '-', 'ⁿ' => 'n', '¹' => '1', '²' => '2', '³' => '3',
        '⁰' | '⁴'..='⁹' => (b'0' + (c as u32 - 0x2070) as u8) as char,
        '₀'..='₉' => (b'0' + (c as u32 - 0x2080) as u8) as char,
        _ => c,
    }).collect()
}
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut next = vec![i + 1];
        for (j, y) in b.iter().enumerate() { next.push((row[j + 1] + 1).min(next[j] + 1).min(row[j] + (x != *y) as usize)); }
        row = next;
    }
    row[b.len()]
}

/// Drop case, punctuation and spacing, but keep what changes the meaning: minus signs (~), decimal points (_), times (*) and divide (/).
fn squash(s: &str, drop_filler: bool) -> String {
    let c: Vec<char> = plain(s).chars().collect();
    let dig = |v: &[char], i: usize| v.get(i).is_some_and(|c| c.is_ascii_digit());
    let mut t: Vec<char> = vec![];
    for (i, ch) in c.iter().enumerate() {
        let after_digit = t.last().is_some_and(|c| c.is_ascii_digit());
        if *ch == ',' && after_digit && dig(&c, i + 1) && dig(&c, i + 2) && dig(&c, i + 3) { continue; }   // 1,000,000
        if ch.is_whitespace() && after_digit && c[i..].iter().find(|c| !c.is_whitespace()).is_some_and(|c| c.is_ascii_digit()) { continue; }   // 0100 1101
        t.push(*ch);
    }
    let gap = |c: Option<&char>| c.is_some_and(|c| c.is_whitespace() || c.is_ascii_digit());
    let mut out = String::new();
    let mut i = 0;
    while i < t.len() {
        let ch = t[i];
        let prev = if i > 0 { t.get(i - 1) } else { None };
        if ch.is_alphabetic() {
            let mut j = i;
            while j < t.len() && (t[j].is_alphabetic() || t[j] == '\'') { j += 1; }
            let w: String = t[i..j].iter().collect();
            let rest: String = t[j..].iter().collect();
            let near_digit = prev.is_some_and(|c| c.is_ascii_digit()) || dig(&t, j);
            i = j;
            if w == "times" || (w == "x" && gap(prev) && gap(t.get(j))) { out.push('*'); }
            else if w == "divided" && rest.trim_start().starts_with("by ") { out.push('/'); i += rest.len() - rest.trim_start().len() + 2; }
            else if w == "minus" && rest.trim_start().starts_with(|c: char| c.is_ascii_digit()) { out.push('~'); }
            else if !(drop_filler && !near_digit && filler(&w)) { out.extend(w.chars().filter(|c| *c != '\'')); }
            continue;
        }
        let next = t.get(i + 1);
        match ch {
            '×' | '*' => out.push('*'),
            '÷' => out.push('/'),
            '/' if gap(prev) || prev == Some(&')') || gap(next) || next == Some(&'(') => out.push('/'),
            '-' if dig(&t, i + 1) && !prev.is_some_and(|c| c.is_alphanumeric() || *c == ')') => out.push('~'),
            '.' if dig(&t, i + 1) && prev.is_some_and(|c| c.is_ascii_digit()) => out.push('_'),
            _ if ch.is_alphanumeric() => out.push(ch),
            _ => {}
        }
        i += 1;
    }
    out
}
/// Only the numbers and operators, so they can be compared exactly.
fn figures(s: &str) -> Vec<String> {
    s.split(|c: char| !(c.is_ascii_digit() || "~_*/".contains(c))).filter(|p| !p.is_empty()).map(String::from).collect()
}
fn same_short(typed: &str, answer: &str) -> bool {
    if typed.is_empty() || answer.is_empty() { return false; }
    if typed == answer { return true; }
    if figures(typed) != figures(answer) { return false; }
    let typos = match answer.chars().count() { 0..=3 => 0, 4..=7 => 1, 8..=15 => 2, _ => 3 };
    distance(typed, answer) <= typos
}
fn without_notes(s: &str) -> String {
    let mut depth = 0;
    s.chars().filter(|c| { if *c == '(' { depth += 1; } let keep = depth == 0; if *c == ')' && depth > 0 { depth -= 1; } keep }).collect()
}
fn short_right(typed: &str, answer: &str) -> bool {
    // "8 (2³)" also accepts "8", but "bits ÷ (8 × 1024)" must not accept "bits ÷"
    let bare = without_notes(answer);
    let bare_ok = bare.trim_end_matches(|c: char| c.is_whitespace() || ".,;:!?".contains(c)).ends_with(|c: char| c.is_alphanumeric());
    let fits = |a: &str| [false, true].into_iter().any(|drop| same_short(&squash(typed, drop), &squash(a, drop)));
    fits(answer) || (bare_ok && fits(&bare))
}

/// Where each word is, as byte ranges. "1,000,000" and "isn't" are one word each.
fn words(s: &str) -> Vec<(usize, usize)> {
    let c: Vec<(usize, char)> = s.char_indices().collect();
    let ch = |i: usize| c.get(i).map(|x| x.1);
    let dig = |i: usize| ch(i).is_some_and(|c| c.is_ascii_digit());
    let mut out = vec![];
    let mut i = 0;
    while i < c.len() {
        if !c[i].1.is_alphanumeric() { i += 1; continue; }
        let start = i;
        let mut all_digits = true;
        while i < c.len() {
            if c[i].1.is_alphanumeric() { all_digits &= c[i].1.is_ascii_digit(); i += 1; }
            else if c[i].1 == ',' && all_digits && dig(i + 1) && dig(i + 2) && dig(i + 3) && !dig(i + 4) { i += 4; }
            else if matches!(c[i].1, '\'' | '’') && ch(i + 1).is_some_and(|c| c.is_alphabetic()) { all_digits = false; i += 1; }
            else { break; }
        }
        out.push((c[start].0, c.get(i).map_or(s.len(), |x| x.0)));
    }
    out
}
/// A word without its ending: "stores", "stored" and "storing" all become "stor".
fn stem(word: &str) -> String {
    let mut w: Vec<char> = plain(word).chars().filter(|c| !"',".contains(*c)).collect();
    if w.iter().any(|c| c.is_ascii_digit()) { return w.into_iter().collect(); }
    let text: String = w.iter().collect();
    for e in ["ings", "ions", "ing", "ion", "ers", "er", "ed", "es", "ly", "s", "e"] {
        if text.ends_with(e) && w.len() >= e.len() + 3 { w.truncate(w.len() - e.len()); break; }
    }
    if w.len() > 1 && w[w.len() - 1] == w[w.len() - 2] { w.pop(); }
    if w.last() == Some(&'y') { w.pop(); w.push('i'); }
    w.into_iter().collect()
}
fn same_word(a: &str, b: &str) -> bool {
    a == b || (a.chars().count().min(b.chars().count()) >= 5 && !a.chars().chain(b.chars()).any(|c| c.is_ascii_digit()) && distance(a, b) <= 1)
}

pub fn mark(typed: &str, answer: &str) -> Marked {
    let said: Vec<String> = words(typed).into_iter().map(|(a, b)| stem(&typed[a..b])).collect();
    let found = |w: &str| said.iter().any(|t| same_word(t, w));
    let mut parts = vec![];
    let mut end = 0;
    for (a, b) in words(answer) {
        if a > end { parts.push((answer[end..a].to_string(), false)); }
        parts.push((answer[a..b].to_string(), found(&stem(&answer[a..b]))));
        end = b;
    }
    if end < answer.len() { parts.push((answer[end..].to_string(), false)); }

    let body = answer.to_lowercase().split("(any ").next().unwrap_or("").to_string();   // "(any two)" is an instruction, not part of the answer
    let mut keys: Vec<String> = vec![];
    for (a, b) in words(&body) { let k = stem(&body[a..b]); if !filler(&plain(&body[a..b])) && !keys.contains(&k) { keys.push(k); } }

    if answer.trim().chars().count() <= 40 || keys.is_empty() {
        let right = short_right(typed, answer) || (!typed.trim().is_empty() && typed.trim() == answer.trim());
        return if right { Marked { rating: 3, parts: vec![(answer.to_string(), true)] } } else { Marked { rating: 1, parts } };
    }
    let hit = keys.iter().filter(|k| found(k)).count();
    Marked { rating: if hit * 2 >= keys.len() { 3 } else if hit * 4 >= keys.len() { 2 } else { 1 }, parts }
}

const N: [&str; 13] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
/// Speech gives "eight" or "8" as it likes. Where the card has the other form, use the card's, since numbers must match exactly.
pub fn spoken(text: &str, answer: &str) -> String {
    let plain_answer = plain(answer);
    let has = |w: &str| words(&plain_answer).into_iter().any(|(a, b)| &plain_answer[a..b] == w);
    let (mut out, mut end) = (String::new(), 0);
    for (a, b) in words(text) {
        let w = text[a..b].to_lowercase();
        let other = N.iter().enumerate().find_map(|(i, n)| if w == *n { Some(i.to_string()) } else if w == i.to_string() { Some(n.to_string()) } else { None });
        out.push_str(&text[end..a]);
        match other { Some(o) if has(&o) && !has(&w) => out.push_str(&o), _ => out.push_str(&text[a..b]) }
        end = b;
    }
    out + &text[end..]
}

/* ---------- wrong options that look right ---------- */
type Rand<'a> = &'a mut dyn FnMut() -> f64;
fn pick(r: Rand, n: usize) -> usize { ((r() * n as f64) as usize).min(n - 1) }
fn has_digit(s: &str) -> bool { s.chars().any(|c| c.is_ascii_digit()) }
fn size(s: &str) -> f64 { s.trim().chars().count().max(1) as f64 }
/// How different two answers look. Up to about 1 they could be answers to the same question; length and numbers matter most.
fn unlike(a: &str, b: &str) -> f64 { (size(a) / size(b)).ln().abs() + if size(a).min(size(b)) <= 40.0 && has_digit(a) != has_digit(b) { 1.0 } else { 0.0 } }
/// The same, for whole cards: the same topic and shared words in the question bring them closer. The luck keeps the options changing.
pub fn apart(a: &Card, b: &Card, r: Rand) -> f64 {
    let keys = |c: &Card| -> Vec<String> { words(&c.question).into_iter().map(|(x, y)| &c.question[x..y]).filter(|w| !filler(&plain(w))).map(stem).collect() };
    let kb = keys(b);
    let shared = keys(a).iter().filter(|k| kb.contains(k)).count().min(3);
    unlike(&a.answer, &b.answer) + if a.topic == b.topic { 0.0 } else { 0.4 } - 0.15 * shared as f64 + r() * 0.4
}
/// A believable wrong number, written the same way: 3 to 4, 1,500 to 1,600, 0.25 to 0.26, 0101 to 0111.
fn near_number(tok: &str, r: Rand) -> String {
    let digits: String = tok.chars().filter(|c| c.is_ascii_digit()).collect();
    let binary = digits.len() >= 4 && digits.chars().all(|c| c < '2') && !(digits.starts_with('1') && digits[1..].chars().all(|c| c == '0'));
    if binary {
        let at = pick(r, tok.len());
        return tok.chars().enumerate().map(|(i, c)| if i == at && c.is_ascii_digit() { if c == '0' { '1' } else { '0' } } else { c }).collect();
    }
    let Ok(v) = digits.parse::<i64>() else { return tok.to_string() };
    if digits.len() > 15 { return tok.to_string(); }
    let mut step = 1;
    while v > 0 && v % (step * 10) == 0 { step *= 10; }
    let m = v / step;
    let new = match pick(r, if m > 12 { 7 } else { 5 }) { 0 => m - 1, 1 => m + 1, 2 => m - 2, 3 => m + 2, 4 => m + 3, 5 => m + 10, _ => m - 10 };
    if new < 0 || (new == 0 && v > 1) { return tok.to_string(); }
    let mut s = (new * step).to_string();
    if let Some(dot) = tok.find('.') {
        let places = tok[dot + 1..].len();
        s = format!("{s:0>w$}", w = places + 1);
        s.insert(s.len() - places, '.');
    } else if tok.contains(',') {
        let mut at = s.len();
        while at > 3 { at -= 3; s.insert(at, ','); }
    }
    s
}
/// The answer with one of its numbers changed, or None if it has none to change.
fn twist(answer: &str, r: Rand) -> Option<String> {
    let c: Vec<(usize, char)> = answer.char_indices().collect();
    let dig = |i: usize| c.get(i).is_some_and(|x| x.1.is_ascii_digit());
    let mut nums: Vec<(usize, usize)> = vec![];
    let mut i = 0;
    while i < c.len() {
        if !dig(i) { i += 1; continue; }
        let start = i;
        let mut dot = false;
        loop {
            if dig(i) { i += 1; }
            else if c.get(i).is_some_and(|x| x.1 == ',') && dig(i + 1) && dig(i + 2) && dig(i + 3) && !dig(i + 4) && !dot { i += 1; }
            else if c.get(i).is_some_and(|x| x.1 == '.') && dig(i + 1) && !dot { dot = true; i += 1; }
            else { break; }
        }
        nums.push((c[start].0, c.get(i).map_or(answer.len(), |x| x.0)));
    }
    if !nums.is_empty() {
        let (a, b) = nums[pick(r, nums.len())];
        return Some(format!("{}{}{}", &answer[..a], near_number(&answer[a..b], r), &answer[b..]));
    }
    let w = words(answer);
    if w.len() > 3 { return None; }   // "one" in a sentence is seldom the point of it
    let (a, b, n) = w.into_iter().find_map(|(a, b)| N.iter().position(|n| *n == answer[a..b].to_lowercase()).map(|n| (a, b, n)))?;
    let to = N[(n + [1, 2, 11, 12][pick(r, 4)]) % 13];
    let to = if answer[a..].starts_with(|c: char| c.is_uppercase()) { format!("{}{}", to[..1].to_uppercase(), &to[1..]) } else { to.into() };
    Some(format!("{}{to}{}", &answer[..a], &answer[b..]))
}
/// Up to three wrong answers that look like the right one, and whether there are enough good ones for a fair question.
pub fn decoys(d: &Deck, c: &Card, r: Rand) -> (Vec<String>, bool) {
    let mut out: Vec<String> = vec![];
    let same = |a: &str, b: &str| squash(a, false) == squash(b, false) || a.trim().eq_ignore_ascii_case(b.trim());
    if size(&c.answer) <= 40.0 {
        for _ in 0..60 {
            if out.len() == 3 { return (out, true); }
            // sometimes change a wrong one again, or the right answer would be the one the others all resemble
            let from = if out.is_empty() || r() < 0.5 { c.answer.clone() } else { out[pick(r, out.len())].clone() };
            let Some(t) = twist(&from, r) else { break };
            if !same(&t, &c.answer) && !out.iter().any(|o| same(o, &t)) { out.push(t); }
        }
    }
    let mut near: Vec<(f64, &Card)> = d.cards.iter().filter(|o| !o.question.trim().eq_ignore_ascii_case(c.question.trim())).map(|o| (apart(c, o, r), o)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut good = out.len();
    for strict in [true, false] {
        if !strict && good >= 2 { break; }
        for (_, o) in &near {
            if out.len() == 3 { break; }
            if strict && unlike(&o.answer, &c.answer) > 0.9 { continue; }
            if short_right(&o.answer, &c.answer) || out.iter().any(|x| same(x, &o.answer)) { continue; }
            out.push(o.answer.clone());
            good += strict as usize;
        }
    }
    (out, good >= 2)
}

/* ---------- card files: one card per line; question, answer, topic, with tabs between ---------- */
pub struct Parsed { pub cards: Vec<[String; 3]>, pub failed: Vec<(usize, String, String)> }
pub fn parse_cards(text: &str) -> Parsed {
    let mut r = Parsed { cards: vec![], failed: vec![] };
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
    for (i, line) in text.split('\n').enumerate() {
        if line.trim().is_empty() { continue; }
        let f: Vec<&str> = line.split('\t').map(|x| x.trim()).collect();
        let why = if f.len() == 1 { "No tab between question and answer".into() } else if f.len() > 3 { format!("Has {} columns; the most is 3", f.len()) }
            else if f[0].is_empty() { "The question is empty".into() } else if f[1].is_empty() { "The answer is empty".into() } else { String::new() };
        if why.is_empty() { r.cards.push([f[0].into(), f[1].into(), f.get(2).copied().unwrap_or("").into()]); } else { r.failed.push((i + 1, line.into(), why)); }
    }
    r
}
pub fn format_cards(cards: &[Card]) -> String {
    let one = |s: &str| s.split(['\t', '\r', '\n']).map(|p| p.trim()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    cards.iter().map(|c| [one(&c.question), one(&c.answer), one(&c.topic)].join("\t")).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: &str = "2026-12-23";
    fn day(n: i64) -> String {   // the day n days after T
        let t = day_num(T).unwrap() + n;
        for y in 2026..2030 { for m in 1..=12 { for d in 1..=31 { let k = format!("{y}-{m:02}-{d:02}"); if day_num(&k) == Some(t) { return k; } } } }
        panic!()
    }
    fn card(progress: Option<Progress>) -> Card { Card { id: "x".into(), question: "q".into(), answer: "a".into(), topic: "".into(), progress } }
    fn deck(cards: Vec<Card>, exam: Option<String>, new_per_day: i64) -> Deck { Deck { id: "d".into(), name: "D".into(), exam_date: exam, new_per_day, cards, best_match: None, extra: Default::default() } }
    fn shown(p: Option<&Progress>, today: &str, exam: Option<&str>) -> Vec<i64> { (1..=4).map(|r| preview(p, r, today, exam)).collect() }
    fn check(answer: &str, cases: &[(&str, u8)]) { for (t, want) in cases { assert_eq!(mark(t, answer).rating, *want, "{t:?} for {answer:?}"); } }
    fn matched(typed: &str, answer: &str) -> Vec<String> { mark(typed, answer).parts.into_iter().filter(|p| p.1).map(|p| p.0).collect() }

    #[test] fn days_count_over_months_years_and_clock_changes() {
        assert_eq!(between("2026-12-31", "2027-01-01"), 1);
        assert_eq!(between("2027-03-27", "2027-03-29"), 2);
        assert_eq!(between("2028-02-28", "2028-03-01"), 2);
        assert_eq!(day_num("1970-01-01").unwrap() - day_num("1969-12-31").unwrap(), 1);
        for bad in ["", "2026-1-1", "2026-13-01", "2026-00-10", "abcd-ef-gh", "+026-01-01", "é026-01-0"] { assert_eq!(day_num(bad), None, "{bad}"); }
    }
    #[test] fn good_grows_1_6_then_by_ease() {
        let (mut p, mut at, mut got) = (None, 0, vec![]);
        for _ in 0..4 { let n = rate(p.as_ref(), 3, &day(at), None); at += n.interval; got.push(n.interval); p = Some(n); }
        assert_eq!(got, [1, 6, 15, 38]);
    }
    #[test] fn button_intervals_never_shrink_from_again_to_easy() {
        assert_eq!(shown(None, T, None), [0, 1, 1, 4]);
        let (mut p, mut at) = (rate(None, 4, T, None), 0);
        for _ in 0..6 { at += p.interval; let s = shown(Some(&p), &day(at), None); assert!(s.windows(2).all(|w| w[0] <= w[1]), "{s:?}"); p = rate(Some(&p), 2, &day(at), None); }
    }
    #[test] fn again_is_due_today_and_counts_towards_tricky() {
        let t1 = day(1);
        let p = rate(Some(&rate(None, 3, T, None)), 1, &t1, None);
        assert_eq!((p.reps, p.ease, p.fails), (0, 2.3, 1));
        assert!(is_due(&card(Some(p.clone())), &t1, None) && !is_tricky(&card(Some(p.clone()))));
        assert!(is_tricky(&card(Some(rate(Some(&p), 1, &t1, None)))));
        let mut p = None;
        for _ in 0..20 { p = Some(rate(p.as_ref(), 1, T, None)); }
        assert_eq!(p.unwrap().ease, 1.3);
    }
    #[test] fn early_and_right_changes_nothing_early_and_wrong_is_due() {
        let (p, t1) = (rate(None, 4, T, None), day(1));
        for r in 2..=4 { assert_eq!(rate(Some(&p), r, &t1, None), p); }
        assert!(is_due(&card(Some(rate(Some(&p), 1, &t1, None))), &t1, None));
    }
    #[test] fn exam_caps_intervals_at_half_the_days_left() {
        let p = Progress { introduced: "2026-11-01".into(), reviewed: "2026-12-01".into(), interval: 22, ease: 2.5, reps: 4, fails: 0 };
        assert_eq!(shown(Some(&p), T, Some(&day(21))), [0, 10, 10, 10]);
        assert_eq!(shown(Some(&p), T, Some(&day(1))), [0, 1, 1, 1]);
        assert_eq!(shown(Some(&p), T, Some("2026-12-22"))[2], 55);   // no cap once the exam has passed
    }
    #[test] fn exam_added_later_pulls_cards_in() {
        let p = Progress { introduced: T.into(), reviewed: T.into(), interval: 60, ease: 2.5, reps: 4, fails: 0 };
        assert_eq!((due_in(&p, T, Some(&day(20))), due_in(&p, T, None)), (10, 60));
    }
    #[test] fn new_cards_follow_the_daily_number_without_an_exam() {
        let blank = |n: usize| vec![card(None); n];
        assert_eq!(new_left(&deck(blank(144), None, 10), T), 10);
        assert_eq!(new_left(&deck(blank(3), None, 10), T), 3);
        let mut c = blank(50); c.extend(vec![card(Some(rate(None, 3, T, None))); 4]);
        assert_eq!(new_left(&deck(c, None, 10), T), 6);
    }
    #[test] fn new_cards_finish_two_days_before_the_exam() {
        for to_exam in [1, 2, 3, 10, 30, 200] {
            let exam = day(to_exam);
            let mut d = deck(vec![card(None); 144], Some(exam.clone()), 1);
            let mut last = 0;
            for n in 0..to_exam {
                let (today, k) = (day(n), new_left(&d, &day(n)));
                if k > 0 { last = n; }
                for c in d.cards.iter_mut().filter(|c| c.progress.is_none()).take(k) { c.progress = Some(rate(None, 3, &today, Some(&exam))); }
                assert_eq!(new_left(&d, &today), 0);   // finishing today's cards must not open more
            }
            assert!(d.cards.iter().all(|c| c.progress.is_some()));
            assert!(to_exam < 2 || last <= to_exam - 2, "{to_exam} days: finished on day {last}");
        }
    }
    fn luck(seed: u64) -> impl FnMut() -> f64 { let mut x = seed * 7919 + 1; move || { x = (x * 1103515245 + 12345) % 2147483648; x as f64 / 2147483648.0 } }
    fn qa(q: &str, a: &str) -> Card { Card { question: q.into(), answer: a.into(), ..card(None) } }
    #[test] fn a_number_is_never_hidden_among_sentences() {
        let mut cards: Vec<Card> = (0..8).map(|i| qa(&format!("Explain {i}"), &format!("A long sentence about bonding, number {i}, that nobody would mistake for a count."))).collect();
        for a in ["3", "Four", "4 bonds", "109.5", "1,500", "1914", "0100 1101", "-128 to 127", "1", "0"] { cards.push(qa(&format!("How many {a}?"), a)); }
        let d = deck(cards.clone(), None, 10);
        for seed in 0..200 {
            let mut r = luck(seed);
            for c in &cards[8..] {
                let (v, fair) = decoys(&d, c, &mut r);
                assert!(fair && v.len() == 3, "{}: {v:?}", c.answer);
                for o in &v {
                    assert!(size(o) <= size(&c.answer) + 3.0 && !short_right(o, &c.answer), "{}: {v:?}", c.answer);
                    assert!(!o.starts_with("--") && o.matches(' ').count() == c.answer.matches(' ').count(), "{}: {v:?}", c.answer);
                }
                assert!(v[0] != v[1] && v[1] != v[2] && v[0] != v[2]);
            }
        }
    }
    #[test] fn a_lone_short_answer_is_not_a_fair_choice() {
        let mut cards: Vec<Card> = (0..6).map(|i| qa(&format!("Explain {i}"), &format!("Idea {i} takes a whole long sentence to put across properly, as most of these do."))).collect();
        cards.push(qa("Which gas?", "Neon"));
        let d = deck(cards.clone(), None, 10);
        let (v, fair) = decoys(&d, &cards[6], &mut luck(1));
        assert!(!fair && v.len() == 3);
        assert!(decoys(&d, &cards[0], &mut luck(1)).1);
    }
    #[test] fn another_right_answer_is_not_offered_as_wrong() {
        let d = deck(vec![qa("Name a noble gas", "Neon"), qa("Name a noble gas", "Argon"), qa("Gas in signs", "neon."), qa("Lightest gas", "Helium")], None, 10);
        for s in 0..20 { assert_eq!(decoys(&d, &d.cards[0], &mut luck(s)).0, ["Helium"]); }
    }
    #[test] fn spoken_numbers_take_the_form_on_the_card() {
        assert_eq!(spoken("Eight bits", "8 bits"), "8 bits");
        assert_eq!(spoken("they have 2 states.", "Two states"), "they have two states.");
        assert_eq!(spoken("nine bits", "8 bits"), "nine bits");   // a wrong number stays wrong
        assert_eq!(spoken("one in 10", "one in ten or 10"), "one in 10");
        assert_eq!(spoken("", "8"), "");
        assert_eq!(mark(&spoken("eight", "8"), "8").rating, 3);
    }
    #[test] fn streak_survives_until_the_day_ends() {
        let d = |v: &[i64]| v.iter().map(|n| day(*n)).collect::<Vec<_>>();
        assert_eq!(streak(&[], T), 0);
        assert_eq!(streak(&d(&[0, 1, 2]), &day(2)), 3);
        assert_eq!(streak(&d(&[0, 1, 2]), &day(3)), 3);
        assert_eq!(streak(&d(&[0, 1, 2]), &day(4)), 0);
        assert_eq!(streak(&d(&[0, 2]), &day(2)), 1);
    }

    #[test] fn short_ignores_case_punctuation_spacing_and_small_typos() {
        check("Merge sort.", &[("merge sort", 3), ("MERGESORT!", 3), ("merg sort", 3), ("bubble sort", 1), ("", 1), ("...", 1)]);
        check("It must be sorted.", &[("sorted", 3), ("it must be sorted", 3), ("unsorted list", 1)]);
        check("AF", &[("af", 3), ("AE", 1), ("a", 1)]);
        check("être", &[("ÊTRE", 3), ("etre", 3)]);
        check("≥", &[("≥", 3), ("≤", 1)]);
    }
    #[test] fn short_numbers_must_be_exact() {
        check("255", &[("255", 3), ("256", 1), ("25", 1)]);
        check("0100 1101", &[("01001101", 3), ("0100 1100", 1)]);
        check("7 bits, giving 128 characters.", &[("7 bits 128 characters", 3), ("7 bits giving 128 charcters", 3), ("8 bits, giving 128 characters", 1)]);
        check("1,000,000", &[("1000000", 3), ("100000", 1)]);
        check("3.5", &[("3.5", 3), ("35", 1)]);
        check("-128 to 127", &[("-128 to 127", 3), ("−128 – 127", 3), ("minus 128 to 127", 3), ("128 to 127", 1)]);
    }
    #[test] fn short_symbols_people_cannot_easily_type() {
        check("2ⁿ", &[("2^n", 3), ("2n", 3), ("n2", 1)]);
        check("8 (2³).", &[("8", 3), ("8 (2^3)", 3), ("9", 1)]);
        check("H₂O", &[("h2o", 3), ("ho", 1)]);
        check("width × height × colour depth", &[("width x height x color depth", 3), ("Width * height * colour depth", 3), ("width times height times colour depth", 3)]);
        check("bits ÷ (8 × 1024 × 1024)", &[("bits / (8*1024*1024)", 3), ("bits/(8x1024x1024)", 3), ("bits divided by (8 x 1024 x 1024)", 3), ("bits × 8 × 1024 × 1024", 1), ("bits", 1), ("bits /", 1)]);
    }
    #[test] fn longer_uses_half_and_a_quarter_of_the_key_words() {
        check("Alpha bravo charlie delta echo foxtrot golf hotel.",
            &[("alpha bravo charlie delta", 3), ("alpha bravo charlie", 2), ("alpha bravo", 2), ("alpha", 1), ("", 1), ("the of and", 1)]);
    }
    #[test] fn longer_ignores_filler_and_endings_but_not_numbers() {
        check("The number of bits used to store the colour of each pixel in the image.", &[("bits storing pixels colours", 3), ("the of to in each", 1)]);
        assert_eq!(matched("it translates programs", "Translated a program, then ran the whole thing again."), ["Translated", "program"]);
        assert_eq!(matched("1025 times", "KiB, MiB, GiB, TiB (each is 1024 times the last)"), ["times"]);
        assert_eq!(matched("1000000", "1,000,000. Network speeds use powers of 10."), ["1,000,000"]);
    }
    #[test] fn highlighted_pieces_rebuild_the_answer() {
        for a in ["Merge sort.", "Nibble: 4. Byte: 8.", "(x) RAM is volatile; ROM isn’t — it keeps data when off!", "日本語 です", "İstanbul ışık (any two) çok uzun bir cevap olmalı burada evet"] {
            for t in ["", "merge", a] { assert_eq!(mark(t, a).parts.iter().map(|p| p.0.as_str()).collect::<String>(), a); }
        }
    }
    #[test] fn files_report_bad_lines_and_carry_on() {
        let r = parse_cards("\u{feff}q1\ta1\tt\r\n\r\nno tab\r\n\tanswer\r\nq\t \r\na\tb\tc\td\r\nq2\ta2\r\n");
        assert_eq!(r.cards, [["q1", "a1", "t"], ["q2", "a2", ""]].map(|c| c.map(String::from)));
        assert_eq!(r.failed.iter().map(|f| f.0).collect::<Vec<_>>(), [3, 4, 5, 6]);
        let mut c = card(None); c.question = "a\tb".into(); c.answer = "c\r\nd".into();
        assert_eq!(format_cards(&[c]), "a b\tc d\t");
    }
    /// CARDS_TXT=path cargo test: every card in a real file imports, exports unchanged, and accepts its own answer.
    #[test] fn a_real_file_if_given() {
        let Ok(path) = std::env::var("CARDS_TXT") else { return };
        let r = parse_cards(&std::fs::read_to_string(path).unwrap());
        println!("{} cards, {} failed", r.cards.len(), r.failed.len());
        assert!(r.failed.is_empty());
        let cards: Vec<Card> = r.cards.iter().map(|[q, a, t]| Card { id: q.clone(), question: q.clone(), answer: a.clone(), topic: t.clone(), progress: None }).collect();
        assert_eq!(parse_cards(&format_cards(&cards)).cards, r.cards);
        for c in &cards { check(&c.answer, &[(&c.answer, 3), (&c.answer.to_uppercase(), 3), ("", 1)]); }
    }
}
