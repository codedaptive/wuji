use crate::{folder_head::FolderHead, store::Store};
use std::collections::{BTreeMap, BTreeSet};
use wuji_types::GitError;

impl Store {
    pub(crate) fn disk_usage_only(&self, refs: &[String]) -> Result<u64, GitError> {
        if refs.is_empty() {
            return Ok(0);
        }
        for name in refs {
            validate(name)?;
        }
        let mut tips = BTreeSet::new();
        for name in refs {
            tips.insert(self.refs.get(name).ok_or_else(|| GitError {
                args: vec![], code: Some(128), stderr: format!("fatal: bad revision '{name}'\n"),
            })?);
        }

        let others = self.refs.iter().filter(|(name, _)| !refs.contains(name)).map(|(_, id)| id);
        let heads = self.folders.values().filter_map(|folder| match &folder.head {
            FolderHead::Branch(name) => self.refs.get(name),
            FolderHead::Detached(id) => Some(id),
        });
        let mut excluded = BTreeSet::new();
        for id in others.chain(heads) {
            if !excluded.contains(id) {
                excluded.extend(self.reachable(Some(id))?.into_keys());
            }
        }
        let mut selected = BTreeMap::new();
        for id in tips {
            if !excluded.contains(id) {
                selected.extend(self.reachable(Some(id))?);
            }
        }
        Ok(selected.into_iter().filter(|(id, _)| !excluded.contains(id))
            .map(|(_, object)| object.bytes().len() as u64).sum())
    }
}

fn validate(name: &str) -> Result<(), GitError> {
    if !name.starts_with("refs/") {
        return Err(GitError::refusal(vec![], format!("not a full ref name: '{name}'")));
    }
    if name.contains("..") || name.contains("@{") || name.contains(char::is_whitespace)
        || name.contains(['\0', '^', '~', ':', '?', '*', '[', '\\'])
    {
        return Err(GitError::refusal(vec![], format!("not a plain ref name: '{name}'")));
    }
    Ok(())
}
