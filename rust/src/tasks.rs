// Tasks: a school list and a personal list (chores and errands).
use crate::prelude::*;

pub fn list_key() -> &'static str { if st().u("taskList") == "personal" { "chores" } else { "tasks" } }

pub fn render_tasks() {
    side::render_up_next();
    let key = list_key();
    let personal = key == "chores";
    let s = st();
    for b in kids(&by_id("task-seg")) { pressed(&b, attr(&b, "data-tl") == s.u("taskList")); }
    hide(&by_id("task-subject-field"), personal);
    toggle_class(&by_id("task-form"), "personal", personal);
    set_text(&by_id("task-text-label"), if personal { "New chore or errand" } else { "New task" });
    set_text(&by_id("task-add"), if personal { "Add" } else { "Add task" });
    let list = by_id("task-list");
    clear(&list);
    let arr = s.list(key);
    let open: Vec<&Task> = arr.iter().filter(|t| !t.done).collect();
    let done: Vec<&Task> = arr.iter().filter(|t| t.done).collect();
    set_text(&by_id("task-count"), &if arr.is_empty() { String::new() } else { format!("{} open, {} done", open.len(), done.len()) });
    hide(&by_id("clear-done"), done.is_empty());
    if arr.is_empty() {
        let _ = list.append_child(&el("li").c("empty").t(if personal { "Nothing here yet. Add chores, errands, anything that is not school." } else { "No tasks yet. Add the first one above." }));
        return;
    }
    for t in open.iter().chain(done.iter()) {
        let id = t.id.clone();
        let bx = input(el("input").a("type", "checkbox").a("id", &format!("task-{}", t.id)));
        bx.set_checked(t.done);
        {
            let id = id.clone();
            on(&bx, "change", move |_| {
                let done = sm(|s| match s.list_mut(key).iter_mut().find(|t| t.id == id) { Some(t) => { t.done = !t.done; t.done } None => false });
                persist(); render_tasks();
                if done { if let Some(b) = opt_id(&format!("task-{id}")) { pulse(&b, "win"); } }
            });
        }
        let subj = if !personal && !t.subject_id.is_empty() { s.subject(&t.subject_id) } else { None };
        let x = el("button").a("type", "button").c("x").a("title", "Delete").a("aria-label", &format!("Delete {}", t.text)).t("×")
            .on("click", move |_| remove_with_undo(task_list, key, &id, "Task deleted.", render_tasks));
        let row = el("li").c(if t.done { "row task done" } else { "row task" }).k(&el("label").k(&bx).k(&el("span").c("t").t(&t.text)));
        let row = match subj { Some(sj) => row.k(&el("span").c("tag").t(&sj.name).a("title", &subject_label(sj))), None => row };
        let _ = list.append_child(&row.k(&x));
    }
}
fn task_list<'a>(s: &'a mut State, key: &str) -> Option<&'a mut Vec<Task>> { Some(s.list_mut(key)) }

pub fn bind() {
    for b in kids(&by_id("task-seg")) {
        let v = attr(&b, "data-tl");
        on(&b, "click", move |_| { sm(|s| s.ui.set("taskList", &v)); persist(); render_tasks(); });
    }
    on_id("task-text", "input", |_| set_disabled(&by_id("task-add"), inp("task-text").value().trim().is_empty()));
    on_id("task-form", "submit", |e| {
        e.prevent_default();
        let text = inp("task-text").value().trim().to_string();
        if text.is_empty() { return; }
        let key = list_key();
        let subject_id = if key == "tasks" { sel("task-subject").value() } else { String::new() };
        let mut extra = Extra::new();
        extra.insert("createdAt".into(), String::from(now().to_iso_string()).into());
        sm(|s| s.list_mut(key).push(Task { id: uid(), text, done: false, subject_id, extra }));
        inp("task-text").set_value("");
        set_disabled(&by_id("task-add"), true);
        persist(); render_tasks();
    });
    on_id("clear-done", "click", |_| {
        let key = list_key();
        let removed: Vec<Task> = sm(|s| { let l = s.list_mut(key); let r = l.iter().filter(|t| t.done).cloned().collect(); l.retain(|t| !t.done); r });
        persist(); render_tasks();
        let n = removed.len();
        toast_undo(&format!("{}{} cleared.", n, if n == 1 { " task" } else { " tasks" }), move || { sm(|s| s.list_mut(key).extend(removed)); persist(); render_tasks(); });
    });
}
