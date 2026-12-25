use std::fs;
use std::path::Path;
use super::{ref_snapshot, State};
use crate::stage::git_out;
use crate::world::World;

pub fn case_push(state: &mut State<'_>) -> Result<String, String> {
    let work = state.work.clone();
    let root = work.parent().ok_or("work has no parent")?;
    let remote = root.join("pub.git");
    let clone = root.join("publisher");
    let remote_text = remote.to_str().ok_or("remote path is not UTF-8")?;
    let clone_text = clone.to_str().ok_or("clone path is not UTF-8")?;
    let before = ref_snapshot(state.world, &work)?;
    git(state.world, root, &["init", "--bare", "-q", "-b", "main", remote_text])?;
    git(state.world, &work, &["remote", "add", "pub", remote_text])?;
    let pushed = state.command(&work, &["push", "main", "--remote", "pub"], &[])?;
    if !pushed.is(0, "pushed") { return Err(pushed.saw); }
    let tip = git_out(state.world, &work, &["rev-parse", "refs/heads/main"]);
    let remote_tip = git(state.world, &work, &["ls-remote", "pub", "refs/heads/main"])?;
    if remote_tip.split_whitespace().next() != Some(tip.as_str()) || tip.is_empty() {
        return Err(format!("remote main differs from {tip}: {remote_tip}"));
    }
    let repeated = state.command(&work, &["push", "main", "--remote", "pub"], &[])?;
    if !repeated.is(0, "already-pushed") { return Err(repeated.saw); }
    git(state.world, root, &["clone", "-q", "-b", "main", remote_text, clone_text])?;
    git(state.world, &clone, &["config", "user.name", "Accept Drive"])?;
    git(state.world, &clone, &["config", "user.email", "accept@example.invalid"])?;
    fs::write(clone.join("publisher.txt"), "other publisher\n").map_err(|e| e.to_string())?;
    git(state.world, &clone, &["add", "publisher.txt"])?;
    git(state.world, &clone, &["commit", "--amend", "-qm", "other publisher"])?;
    let other = git_out(state.world, &clone, &["rev-parse", "HEAD"]);
    git(state.world, &clone, &["push", "-q", "--force", "origin", "main"])?;
    let reply = state.command(&work, &["push", "main", "--remote", "pub"], &[])?;
    if !reply.is(3, "remote-diverged") { return Err(reply.saw); }
    let remote_tip = git(state.world, &work, &["ls-remote", "pub", "refs/heads/main"])?;
    if remote_tip.split_whitespace().next() != Some(other.as_str()) || other.is_empty() {
        return Err(format!("remote did not retain the publisher's commit: {remote_tip}"));
    }
    let evidence = git(state.world, &work, &["ls-remote", "pub", "refs/wuji/evidence/*"])?;
    if !evidence.trim().is_empty() { return Err(format!("remote evidence refs: {evidence}")); }
    if before != ref_snapshot(state.world, &work)? { return Err("a local ref moved".to_string()); }
    Ok(format!("pushed, already-pushed, then remote-diverged with the remote kept at {other}"))
}

fn git(world: &World, cwd: &Path, args: &[&str]) -> Result<String, String> {
    let ran = world.git(cwd, args);
    if ran.code != Some(0) { return Err(format!("git {}: {}", args.join(" "), ran.seen())); }
    Ok(ran.stdout)
}
