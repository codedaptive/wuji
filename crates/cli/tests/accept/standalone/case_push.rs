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
    let ahead = publish(state.world, &clone, "ahead", &["push", "-q", "origin", "main"])?;
    let reply = state.command(&work, &["push", "main", "--remote", "pub"], &[])?;
    if !reply.is(0, "remote-ahead") { return Err(reply.saw); }
    remote_holds(state.world, &work, &ahead)?;
    let parent = git_out(state.world, &work, &["rev-parse", "--verify", "-q", "refs/heads/main^"]);
    if parent.is_empty() {
        git(state.world, &clone, &["checkout", "-q", "--orphan", "diverged"])?;
    } else {
        git(state.world, &clone, &["checkout", "-q", "--detach", &parent])?;
    }
    let diverged = publish(state.world, &clone, "diverged", &["push", "-q", "--force", "origin", "HEAD:refs/heads/main"])?;
    let reply = state.command(&work, &["push", "main", "--remote", "pub"], &[])?;
    if !reply.is(3, "remote-diverged") { return Err(reply.saw); }
    remote_holds(state.world, &work, &diverged)?;
    let evidence = git(state.world, &work, &["ls-remote", "pub", "refs/wuji/evidence/*"])?;
    if !evidence.trim().is_empty() { return Err(format!("remote evidence refs: {evidence}")); }
    if before != ref_snapshot(state.world, &work)? { return Err("a local ref moved".to_string()); }
    Ok(format!("pushed, already-pushed, remote-ahead at {ahead}, then remote-diverged with the remote kept at {diverged}"))
}

fn publish(world: &World, clone: &Path, text: &str, push: &[&str]) -> Result<String, String> {
    fs::write(clone.join("publisher.txt"), format!("{text}\n")).map_err(|e| e.to_string())?;
    git(world, clone, &["add", "publisher.txt"])?;
    git(world, clone, &["commit", "-qm", text])?;
    let commit = git_out(world, clone, &["rev-parse", "HEAD"]);
    git(world, clone, push)?;
    Ok(commit)
}

fn remote_holds(world: &World, work: &Path, commit: &str) -> Result<(), String> {
    let remote_tip = git(world, work, &["ls-remote", "pub", "refs/heads/main"])?;
    if commit.is_empty() || remote_tip.split_whitespace().next() != Some(commit) {
        return Err(format!("remote main is not the second clone's {commit}: {remote_tip}"));
    }
    Ok(())
}

fn git(world: &World, cwd: &Path, args: &[&str]) -> Result<String, String> {
    let ran = world.git(cwd, args);
    if ran.code != Some(0) { return Err(format!("git {}: {}", args.join(" "), ran.seen())); }
    Ok(ran.stdout)
}
