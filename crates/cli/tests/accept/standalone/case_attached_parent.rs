use std::fs;
use super::{ref_snapshot, State};

pub fn case_attached_parent(state: &mut State<'_>) -> Result<String, String> {
    let work = state.work.clone();
    let folder = work.parent().ok_or("work has no parent")?.join("a");
    fs::write(folder.join("edit/a/001.txt"), "attached parent change\n").map_err(|e| e.to_string())?;
    let saved = state.command(&folder, &["save", "attached parent change"], &["refs/heads/work-a"])?;
    if !saved.is(0, "saved") { return Err(saved.saw); }
    let rebase = state.command(&folder, &["join"], &["refs/heads/work-a"])?;
    if !rebase.is(0, "rebased") { return Err(rebase.saw); }
    let before = ref_snapshot(state.world, &work)?;
    let attached = state.world.git(&work, &["switch", "main"]);
    if attached.code != Some(0) { return Err(attached.seen()); }
    let attached_refs = ref_snapshot(state.world, &work);
    let refused = state.command(&folder, &["join"], &[]);
    let detach_before = ref_snapshot(state.world, &work);
    let detached = state.world.git(&work, &["switch", "--detach"]);
    if detached.code != Some(0) { return Err(detached.seen()); }
    let detach_after = ref_snapshot(state.world, &work)?;
    if attached_refs? != before || detach_before? != detach_after { return Err("switch moved a ref".to_string()); }
    let refused = refused?;
    if !refused.is(3, "checked-out") || !refused.lines.iter().any(|line| line.contains(work.to_string_lossy().as_ref())) {
        return Err(refused.saw);
    }
    let joined = state.command(&folder, &["join"], &["refs/heads/main"])?;
    if !joined.is(0, "joined") { return Err(joined.saw); }
    let after = ref_snapshot(state.world, &work)?;
    if before.get("refs/heads/main") == after.get("refs/heads/main")
        || after.get("refs/heads/main") != after.get("refs/heads/work-a") {
        return Err("main did not advance to work-a".to_string());
    }
    Ok("attached parent refused without ref moves; detached parent joined".to_string())
}
