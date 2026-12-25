use std::fs;
use super::State;
use crate::stage::git_out;

pub fn case_either_order(state: &mut State<'_>, first: &str) -> Result<String, String> {
    let work = state.work.clone();
    let parent = work.parent().ok_or("work has no parent")?;
    let second = if first == "a" { "b" } else { "a" };
    for name in [first, second] {
        let folder = parent.join(name);
        let branch = format!("refs/heads/work-{name}");
        for n in 0..20 {
            fs::write(folder.join(format!("edit/{name}/{n:03}.txt")), format!("changed {name} {n}\n"))
                .map_err(|e| e.to_string())?;
        }
        let save = state.command(&folder, &["save", "standalone edit"], &[&branch])?;
        if !save.is(0, "saved") { return Err(save.saw); }
        let allowed = if name == first { "refs/heads/main" } else { branch.as_str() };
        let join = state.command(&folder, &["join"], &[allowed])?;
        if name == first {
            if !join.is(0, "joined") { return Err(join.saw); }
            let main = git_out(state.world, &work, &["rev-parse", "main"]);
            let tip = git_out(state.world, &work, &["rev-parse", &branch]);
            if main.is_empty() || main != tip { return Err(format!("main {main} differs from {branch} {tip}")); }
        } else {
            if !join.is(0, "rebased") { return Err(join.saw); }
            let joined = state.command(&folder, &["join"], &["refs/heads/main"])?;
            if !joined.is(0, "joined") { return Err(joined.saw); }
            let main = git_out(state.world, &work, &["rev-parse", "main"]);
            let tip = git_out(state.world, &work, &["rev-parse", &branch]);
            if main.is_empty() || main != tip { return Err(format!("main {main} differs from {branch} {tip}")); }
        }
    }
    for name in ["a", "b"] {
        for n in 0..20 {
            let file = format!("main:edit/{name}/{n:03}.txt");
            let content = git_out(state.world, &work, &["show", &file]);
            if content != format!("changed {name} {n}") { return Err(format!("{file}: {content}")); }
        }
    }
    let diff = state.world.git(&work, &["diff", "--quiet", "grand", "main", "--", "deps"]);
    if diff.code != Some(0) { return Err(format!("deps changed: {}", diff.seen())); }
    let tree = git_out(state.world, &work, &["rev-parse", "main^{tree}"]);
    if tree.is_empty() { return Err("main tree could not be read".to_string()); }
    Ok(tree)
}
