use crate::{history_changes::history_changes, object::Object, patch_lines::patch_lines, sha1::sha1, GitMemory};
use std::path::PathBuf;
use wuji_api::GitHistory;
use wuji_types::{dropped_as_emptied, GitError, MergeTreeOutcome, Oid, PatchId, RefUpdate, ReplayOutcome, TreeEntryKind};

impl GitHistory for GitMemory {
    fn is_ancestor(&self, a: &Oid, b: &Oid) -> Result<bool, GitError> {
        Ok(self.begin("is_ancestor")?.common_ancestor(a, b)?.as_ref() == Some(a))
    }

    fn merge_base(&self, a: &Oid, b: &Oid) -> Result<Option<Oid>, GitError> {
        self.begin("merge_base")?.common_ancestor(a, b)
    }

    fn rev_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> {
        self.begin("rev_list")?.history_range(base, tip, false)
    }

    fn first_parent_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> {
        self.begin("first_parent_list")?.history_range(base, tip, true)
    }

    fn changed_files(&self, a: &Oid, b: &Oid) -> Result<Vec<PathBuf>, GitError> {
        let store = self.begin("changed_files")?;
        Ok(history_changes(&store.entries(a)?, &store.entries(b)?)
            .map(|(path, _, _)| PathBuf::from(path)).collect())
    }

    fn patch_id(&self, commit: &Oid) -> Result<Option<PatchId>, GitError> {
        let store = self.begin("patch_id")?;
        let info = store.commit_info(commit)?;
        let old = info.parents.first().map(|id| store.entries(id)).transpose()?.unwrap_or_default();
        let blob = |entry: Option<&(TreeEntryKind, Oid)>| match entry.map(|(_, id)| store.object(id)).transpose()? {
            Some(Object::Blob(bytes)) => Ok(bytes.as_slice()),
            None => Ok(&[][..]),
            _ => Err(GitError::refusal(vec![], "expected a blob")),
        };
        let mut bytes = Vec::new();
        for (path, before, after) in history_changes(&old, &store.entries(&info.tree)?) {
            bytes.extend_from_slice(path.as_bytes());
            bytes.push(0);
            bytes.push(u8::from(before.is_some()));
            bytes.push(u8::from(after.is_some()));
            let (old_kind, new_kind) = (kind(before), kind(after));
            if old_kind != new_kind {
                bytes.extend(format!("{old_kind:?} {new_kind:?}\n").bytes());
            }
            for (tag, line) in patch_lines(blob(before)?, blob(after)?).into_iter().flatten() {
                bytes.push(tag);
                bytes.extend(line.iter().filter(|b| !b.is_ascii_whitespace() && **b != 0x0b));
                bytes.push(b'\n');
            }
        }
        if bytes.is_empty() {
            return Ok(None);
        }
        PatchId::parse(&sha1(bytes)).map(Some)
    }

    fn range_diff_ranges(&self, _: &Oid, _: &Oid, _: &Oid, _: &Oid) -> Result<String, GitError> {
        drop(self.begin("range_diff_ranges")?);
        Err(GitError::refusal(vec![], "git-memory holds no git output text"))
    }

    fn merge_tree(
        &self, _: &Oid, merge_base: Option<&Oid>, ours: &Oid, theirs: &Oid,
    ) -> Result<MergeTreeOutcome, GitError> {
        let mut store = self.begin("merge_tree")?;
        let base = match merge_base {
            Some(id) => Some(id.clone()),
            None => store.common_ancestor(ours, theirs)?,
        };
        store.merge_files(base.as_ref(), ours, theirs)
    }

    fn replay(&self, _: &Oid, onto: &Oid, base: &Oid, tip_ref: &str) -> Result<ReplayOutcome, GitError> {
        let mut store = self.begin("replay")?;
        let tip = store.refs.get(tip_ref).cloned()
            .ok_or_else(|| GitError::refusal(vec![], format!("unknown ref: {tip_ref}")))?;
        let range = store.history_range(base, &tip, false)?;
        for id in &range {
            if store.commit_info(id)?.parents.len() > 1 {
                return Err(GitError {
                    args: vec![],
                    code: Some(128),
                    stderr: "fatal: replaying merge commits is not supported yet!".into(),
                });
            }
        }
        let mut current = onto.clone();
        for id in range {
            let Object::Commit(info, committer) = store.object(&id)?.clone() else {
                return Err(GitError::refusal(vec![], format!("not a commit: {id}")));
            };
            let merged = store.merge_files(info.parents.first(), &current, &info.tree)?;
            let MergeTreeOutcome::Clean(tree) = merged else {
                return Ok(ReplayOutcome::Conflicted);
            };
            let emptied = !store.keep_emptied && {
                let tip_tree = store.commit_info(&current)?.tree.clone();
                dropped_as_emptied(&tree, &tip_tree, &info.tree, || match info.parents.first() {
                    Some(parent) => store.commit_info(parent).map(|commit| commit.tree.clone()),
                    None => store.tree_of_files(&[]),
                })?
            };
            if emptied {
                continue;
            }
            current = store.commit_tree(&tree, &[current], &info.message, Some(&info.author), Some(&committer))?;
        }
        Ok(ReplayOutcome::Replayed(vec![RefUpdate {
            refname: tip_ref.into(), old: Some(tip), new: current,
        }]))
    }

    fn replay_available(&self) -> Result<bool, GitError> {
        Ok(!self.begin("replay_available")?.replay_unavailable)
    }
}

fn kind(entry: Option<&(TreeEntryKind, Oid)>) -> TreeEntryKind {
    entry.map_or(TreeEntryKind::File, |(kind, _)| *kind)
}
