use std::fs;
use std::path::Path;
use super::{ref_moves::ref_moves, ref_snapshot, State};
use crate::stage::git_out;
use crate::world::World;

const TRACKING: &str = "refs/remotes/pub/main";

pub fn case_push(state: &mut State<'_>) -> Result<String, String> {
    let work = state.work.clone();
    let root = work.parent().ok_or("work has no parent")?;
    let remote = root.join("pub.git");
    let clone = root.join("publisher");
    let remote_text = remote.to_str().ok_or("remote path is not UTF-8")?;
    let clone_text = clone.to_str().ok_or("clone path is not UTF-8")?;
    let mut before = ref_snapshot(state.world, &work)?;
    state.world.git_ok(root, &["init", "--bare", "-q", "-b", "main", remote_text])?;
    state.world.git_ok(&work, &["remote", "add", "pub", remote_text])?;
    let pushed = state.command(&work, &["push", "main", "--remote", "pub"], &[TRACKING])?;
    if !pushed.is(0, "pushed") { return Err(pushed.saw); }
    let tip = git_out(state.world, &work, &["rev-parse", "refs/heads/main"]);
    remote_holds(state.world, &work, &tip)?;
    let refs = ref_snapshot(state.world, &work)?;
    let held = refs.get(TRACKING).map_or("absent", String::as_str);
    if tip.is_empty() || held != tip { return Err(format!("after pushed, {TRACKING} is {held}, main's tip is {tip}")); }
    let repeated = state.command(&work, &["push", "main", "--remote", "pub"], &[])?;
    if !repeated.is(0, "already-pushed") { return Err(repeated.saw); }
    state.world.git_ok(root, &["clone", "-q", "-b", "main", remote_text, clone_text])?;
    state.world.git_ok(&clone, &["config", "user.name", "Accept Drive"])?;
    state.world.git_ok(&clone, &["config", "user.email", "accept@example.invalid"])?;
    let ahead = publish(state.world, &clone, "ahead", &["push", "-q", "origin", "main"])?;
    let unfetched = ref_snapshot(state.world, &work)?;
    state.world.git_ok(&work, &["fetch", "-q", "pub", "main"])?;
    let fetched = ref_snapshot(state.world, &work)?;
    let moved = ref_moves(&unfetched, &fetched);
    let held = fetched.get(TRACKING).map_or("absent", String::as_str);
    if moved != [TRACKING] || held != ahead {
        return Err(format!("the user's fetch moved {moved:?}; {TRACKING} is {held}, the remote's main is {ahead}"));
    }
    let reply = state.command(&work, &["push", "main", "--remote", "pub"], &[])?;
    if !reply.is(0, "remote-ahead") { return Err(reply.saw); }
    remote_holds(state.world, &work, &ahead)?;
    let parent = git_out(state.world, &work, &["rev-parse", "--verify", "-q", "refs/heads/main^"]);
    if parent.is_empty() {
        state.world.git_ok(&clone, &["checkout", "-q", "--orphan", "diverged"])?;
    } else {
        state.world.git_ok(&clone, &["checkout", "-q", "--detach", &parent])?;
    }
    let diverged = publish(state.world, &clone, "diverged", &["push", "-q", "--force", "origin", "HEAD:refs/heads/main"])?;
    let reply = state.command(&work, &["push", "main", "--remote", "pub"], &[])?;
    if !reply.is(3, "remote-diverged") { return Err(reply.saw); }
    remote_holds(state.world, &work, &diverged)?;
    let evidence = state.world.git_ok(&work, &["ls-remote", "pub", "refs/wuji/evidence/*"])?;
    if !evidence.trim().is_empty() { return Err(format!("remote evidence refs: {evidence}")); }
    let mut after = ref_snapshot(state.world, &work)?;
    before.remove(TRACKING);
    after.remove(TRACKING);
    if before != after { return Err("a local ref moved".to_string()); }
    Ok(format!("pushed with {TRACKING} at main's tip, already-pushed, the user's fetch moving only {TRACKING} to {ahead}, remote-ahead at {ahead}, then remote-diverged with the remote kept at {diverged}"))
}

fn publish(world: &World, clone: &Path, text: &str, push: &[&str]) -> Result<String, String> {
    fs::write(clone.join("publisher.txt"), format!("{text}\n")).map_err(|e| e.to_string())?;
    world.git_ok(clone, &["add", "publisher.txt"])?;
    world.git_ok(clone, &["commit", "-qm", text])?;
    let commit = git_out(world, clone, &["rev-parse", "HEAD"]);
    world.git_ok(clone, push)?;
    Ok(commit)
}

fn remote_holds(world: &World, work: &Path, commit: &str) -> Result<(), String> {
    let remote_tip = world.git_ok(work, &["ls-remote", "pub", "refs/heads/main"])?;
    if commit.is_empty() || remote_tip.split_whitespace().next() != Some(commit) {
        return Err(format!("remote main is not {commit}: {remote_tip}"));
    }
    Ok(())
}
