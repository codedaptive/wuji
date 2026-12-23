use wuji_api::{GitRepo, GitObjects, GitHistory};
use super::{folded_tree, HomedHunk, PathText, RewriteRound};
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_commit::replay_commit;
use crate::step::Step;
use crate::{JoinError, JoinRunError};
use wuji_types::{MergeTreeOutcome, Oid};
use std::path::{Path, PathBuf};

pub(crate) fn absorb_rewrite<G: ?Sized + GitRepo + GitObjects + GitHistory>(
    git: &G,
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

fn first_parent<G: ?Sized + GitObjects>(git: &G, commit: &Oid) -> Result<Oid, JoinRunError> {
    let info = git.commit_info(commit).map_err(JoinRunError::Git)?;
    info.parents.into_iter().next().ok_or_else(|| JoinRunError::Replay(JoinError::RootCommit(commit.clone())))
}

fn replay_conflict(hunks: &[&HomedHunk], before: &[Oid], files: &[PathBuf]) -> Vec<usize> {
    let earlier: Vec<usize> = (0..hunks.len()).filter(|&index| before.contains(&hunks[index].home)).collect();
    let touched = in_files(hunks, &earlier, files);
    if !touched.is_empty() {
        return touched;
    }
    before.iter().rev().map(|commit| homed_in(hunks, commit)).find(|own| !own.is_empty()).unwrap_or_default()
}

fn homed_in(hunks: &[&HomedHunk], home: &Oid) -> Vec<usize> {
    hunks.iter().enumerate().filter(|(_, homed)| &homed.home == home).map(|(index, _)| index).collect()
}

fn in_files(hunks: &[&HomedHunk], indexes: &[usize], files: &[PathBuf]) -> Vec<usize> {
    indexes.iter().copied().filter(|&index| files.iter().any(|file| file == Path::new(&hunks[index].path))).collect()
}
