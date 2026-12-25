use std::fs;
use super::{ref_snapshot, State};
use crate::stage::git_out;

pub fn case_immediate_parent(state: &mut State<'_>) -> Result<String, String> {
    let work = state.work.clone();
    let root = work.parent().ok_or("work has no parent")?;
    let folder = root.join("c");
    let parent = root.join("a");
    let made = state.command(&work, &["folder", "new", "../c", "--parent", "work-a", "--branch", "work-c", "--paths", "edit/a"], &["refs/heads/work-c"])?;
    if !made.is(0, "made") { return Err(made.saw); }
    fs::write(folder.join("edit/a/000.txt"), "child change\n").map_err(|e| e.to_string())?;
    let saved = state.command(&folder, &["save", "child change"], &["refs/heads/work-c"])?;
    if !saved.is(0, "saved") { return Err(saved.saw); }
    fs::write(parent.join("edit/a/001.txt"), "parent change\n").map_err(|e| e.to_string())?;
    let refused = state.command(&folder, &["join"], &[])?;
    if !refused.is(3, "checked-out") || !refused.lines.iter().any(|line| line.contains(parent.to_string_lossy().as_ref())) {
        return Err(refused.saw);
    }
    let saved = state.command(&parent, &["save", "parent change"], &["refs/heads/work-a"])?;
    if !saved.is(0, "saved") { return Err(saved.saw); }
    let rebased = state.command(&folder, &["join"], &["refs/heads/work-c"])?;
    if !rebased.is(0, "rebased") { return Err(rebased.saw); }
    let before = ref_snapshot(state.world, &work)?;
    let joined = state.command(&folder, &["join"], &["refs/heads/work-a"])?;
    if !joined.is(0, "joined") { return Err(joined.saw); }
    let after = ref_snapshot(state.world, &work)?;
    if before.get("refs/heads/work-a") == after.get("refs/heads/work-a")
        || after.get("refs/heads/work-a") != after.get("refs/heads/work-c") {
        return Err("work-a did not advance to work-c".to_string());
    }
    if before.get("refs/heads/main") != after.get("refs/heads/main") || before.get("refs/heads/grand") != after.get("refs/heads/grand") {
        return Err("main or grand moved".to_string());
    }
    let head = git_out(state.world, &parent, &["rev-parse", "HEAD"]);
    if Some(&head) != after.get("refs/heads/work-a") { return Err("a did not follow work-a".to_string()); }
    let status = state.world.git(&parent, &["status", "--porcelain"]);
    if status.code != Some(0) || !status.stdout.trim().is_empty() { return Err(format!("a is not clean: {}", status.stdout)); }
    for (file, expected) in [("000.txt", "child change\n"), ("001.txt", "parent change\n")] {
        let text = fs::read_to_string(parent.join("edit/a").join(file)).map_err(|e| e.to_string())?;
        if text != expected { return Err(format!("a has unexpected {file}: {text}")); }
    }
    Ok("dirty parent refused; saved parent followed the child join".to_string())
}
