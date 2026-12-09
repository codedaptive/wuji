//! absorb_rewrite: one round of absorb's rewrite of the request's own commits with a set of homed hunks. No unit
//! test: it runs git; the absorb ZITs in crates/join/tests/absorb/main.rs cover it: three commits taking two folds,
//! an executable file, and a fold that conflicts with a later commit and is dropped while another folds.

use super::{folded_tree, HomedHunk, PathText, RewriteRound};
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_commit::replay_commit;
use crate::step::Step;
use crate::{JoinError, JoinRunError};
use gitio::{Git, MergeTreeOutcome, Oid};
use std::path::{Path, PathBuf};

/// Rewrites `rewritable` (the own commits the zone does not hold, oldest first) from the oldest that is the home of
/// one of `hunks`; the commits before it stay. That commit is taken as it is (its parent is unchanged); each later
/// one is replayed with replay_commit onto the rewritten commit before it, merge attributes from `t` (the request
/// tip), reading no remembered resolution and passing no receipts (the new tip must be `t`'s tree with only the
/// folded hunks, SPEC-join WO-join-10; absorb is no merge onto a moved side). A home is then given its hunks: merge_tree with merge base `t` of the replayed commit and
/// folded_tree(its hunks), committed on the commit before it with its message and author. A replayed commit with no
/// hunks that becomes empty stays out. Drop names the hunks to leave when a step fails: a home that replays empty leaves all
/// its hunks (`emptied`); a replay of D that conflicts leaves the hunks of the homes before D in its conflicted
/// files, or every hunk of the nearest home before D when none is there; a fold that conflicts leaves its own hunks
/// in the conflicted files, or all of them when none is there. Writes objects only; no ref moves.
pub(crate) fn absorb_rewrite(
    git: &Git,
    t: &Oid,
    rewritable: &[Oid],
    texts: &[PathText],
    hunks: &[&HomedHunk],
) -> Result<RewriteRound, JoinRunError> {
    let Some(start) = rewritable.iter().position(|commit| hunks.iter().any(|homed| &homed.home == commit)) else {
        return Ok(RewriteRound::Done { tip: t.clone(), into: Vec::new() });
    };
    let mut running = first_parent(git, &rewritable[start])?;
    let mut into = Vec::new();
    for (at, commit) in rewritable.iter().enumerate().skip(start) {
        let own = homed_in(hunks, commit);
        let replayed = if at == start {
            commit.clone()
        } else {
            match replay_commit(git, t, &running, commit, Remembering::Off, &Receipts(&|_: &Path| false))
                .map_err(JoinRunError::Replay)?
                .answer
            {
                Step::Clean(id) => id,
                Step::Dropped if own.is_empty() => continue,
                Step::Dropped => return Ok(RewriteRound::Drop { hunks: own, emptied: true }),
                Step::Conflicted { files, .. } => {
                    let dropped = replay_conflict(hunks, &rewritable[start..at], &files);
                    return Ok(RewriteRound::Drop { hunks: dropped, emptied: false });
                }
            }
        };
        if own.is_empty() {
            running = replayed;
            continue;
        }
        let own_hunks: Vec<&HomedHunk> = own.iter().map(|&index| hunks[index]).collect();
        let x = folded_tree(git, t, texts, &own_hunks)?;
        match git.merge_tree(t, Some(t), &replayed, &x).map_err(JoinRunError::Git)? {
            MergeTreeOutcome::Clean(tree) => {
                let info = git.commit_info(commit).map_err(JoinRunError::Git)?;
                running = git
                    .commit_tree(&tree, &[running], &info.message, Some(&info.author), None)
                    .map_err(JoinRunError::Git)?;
                into.push((commit.clone(), running.clone()));
            }
            MergeTreeOutcome::Conflicted { files, .. } => {
                let touched = in_files(hunks, &own, &files);
                let dropped = if touched.is_empty() { own } else { touched };
                return Ok(RewriteRound::Drop { hunks: dropped, emptied: false });
            }
        }
    }
    Ok(RewriteRound::Done { tip: running, into })
}

/// `commit`'s first parent; a root commit is refused as replay refuses one.
fn first_parent(git: &Git, commit: &Oid) -> Result<Oid, JoinRunError> {
    let info = git.commit_info(commit).map_err(JoinRunError::Git)?;
    info.parents.into_iter().next().ok_or_else(|| JoinRunError::Replay(JoinError::RootCommit(commit.clone())))
}

/// The hunks to leave when replaying the commit after `before` conflicts at `files`: those homed in `before` whose
/// path is among `files`, or, when none is, every hunk of the last of `before` that is a home.
fn replay_conflict(hunks: &[&HomedHunk], before: &[Oid], files: &[PathBuf]) -> Vec<usize> {
    let earlier: Vec<usize> = (0..hunks.len()).filter(|&index| before.contains(&hunks[index].home)).collect();
    let touched = in_files(hunks, &earlier, files);
    if !touched.is_empty() {
        return touched;
    }
    before.iter().rev().map(|commit| homed_in(hunks, commit)).find(|own| !own.is_empty()).unwrap_or_default()
}

/// The indexes of the hunks whose home is `home`.
fn homed_in(hunks: &[&HomedHunk], home: &Oid) -> Vec<usize> {
    hunks.iter().enumerate().filter(|(_, homed)| &homed.home == home).map(|(index, _)| index).collect()
}

/// Those of `indexes` whose path is among `files`.
fn in_files(hunks: &[&HomedHunk], indexes: &[usize], files: &[PathBuf]) -> Vec<usize> {
    indexes.iter().copied().filter(|&index| files.iter().any(|file| file == Path::new(&hunks[index].path))).collect()
}
