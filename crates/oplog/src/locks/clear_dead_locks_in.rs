use super::claim_clear_guard::claim_clear_guard;
use super::classify_lock_file::classify_lock_file;
use super::file_name::file_name;
use super::judge_lock::judge_lock;
use super::judged_lock::JudgedLock;
use super::lock_file_kind::LockFileKind;
use super::lock_member_kind::lock_member_kind;
use super::reap_guard_path::reap_guard_path;
use super::remove_stale_lock::remove_stale_lock;
use super::{current_lock_record, takeover_guard_path, LockError};
use wuji_api::{LockFiles, OplogStore};
use wuji_types::{lock_file_name, LockName};

pub fn clear_dead_locks_in(store: OplogStore<'_>, held: &[LockName]) -> Result<Vec<String>, LockError> {
    let host = store.process.host_name()?;
    let me = current_lock_record(store, "clear_dead_locks")?;
    let files = store.locks;
    let mut judged = Vec::new();
    for name in unheld(files, held)? {
        let group = judge_lock(store, &files.path(&name), &host, None)?;
        if !group.dead.is_empty() {
            judged.push(group);
        }
    }
    let paths: Vec<_> = judged.iter().map(|group| {
        let guard = takeover_guard_path(&group.path);
        match &group.guard {
            Some(holder) => reap_guard_path(&guard, holder),
            None => guard,
        }
    }).collect();
    let mut claims = Vec::new();
    for (group, path) in judged.iter().zip(&paths) {
        let claim = claim_clear_guard(files, group, path, &me, &mut claims)?;
        claims.push(claim);
    }
    for (group, claim) in judged.iter().zip(&claims) {
        let ignore = claim.as_ref().map(|token| token.1);
        if judge_lock(store, &group.path, &host, ignore)? != *group {
            return Err(LockError::Contended { path: group.path.clone(), removed_guards: vec![] });
        }
    }
    remove_judged(files, judged)
}

fn unheld(files: &dyn LockFiles, held: &[LockName]) -> Result<Vec<String>, LockError> {
    let held = held.iter().map(lock_file_name).collect::<Result<Vec<_>, _>>()?;
    let listed = files.list()?;
    let mut free = Vec::new();
    for file in &listed {
        let Some((base, kind)) = classify_lock_file(file) else { continue };
        if !joins_any(files, &listed, file, &held)? {
            free.push((file, base, kind));
        }
    }
    let mut names: Vec<String> = free.iter()
        .filter(|(_, _, kind)| *kind == LockFileKind::Lock)
        .map(|(_, base, _)| base.clone()).collect();
    for (file, base, kind) in free {
        if kind != LockFileKind::Lock && !joins_any(files, &listed, file, &names)? {
            names.push(base);
        }
    }
    names.sort_unstable();
    Ok(names)
}

fn joins_any(files: &dyn LockFiles, listed: &[String], file: &str, locks: &[String]) -> Result<bool, LockError> {
    for lock in locks {
        if lock_member_kind(files, listed, file, lock)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn remove_judged(files: &dyn LockFiles, judged: Vec<JudgedLock>) -> Result<Vec<String>, LockError> {
    let mut removed = Vec::new();
    for group in judged {
        let lock = file_name(&group.path)?;
        for (name, record) in group.dead {
            let deleted = if name == lock {
                remove_stale_lock(files, &group.path, &record)?
            } else {
                files.remove(&name)?
            };
            if deleted {
                removed.push(name);
            }
        }
    }
    removed.sort_unstable();
    Ok(removed)
}
