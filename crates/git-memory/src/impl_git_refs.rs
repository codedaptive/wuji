use crate::{folder_head_pair::folder_head_pair, object::Object, GitMemory};
use wuji_api::GitRefs;
use wuji_types::{GitError, Oid, OperationLabel, RefUpdate, UpdateRefsOutcome};

impl GitRefs for GitMemory {
    fn read_ref(&self, refname: &str) -> Result<Option<Oid>, GitError> {
        let store = self.begin("read_ref")?;
        full_ref(refname)?;
        Ok(store.refs.get(refname).cloned())
    }

    fn list_refs(&self, prefix: &str) -> Result<Vec<(Oid, String)>, GitError> {
        Ok(self.begin("list_refs")?.refs.iter()
            .filter(|(name, _)| name.starts_with(prefix))
            .map(|(name, id)| (id.clone(), name.clone())).collect())
    }

    fn rev_parse(&self, rev: &str) -> Result<Option<Oid>, GitError> {
        let store = self.begin("rev_parse")?;
        let id = match rev {
            "HEAD" => folder_head_pair(&store.folder(&self.top)?.head, &store.refs).1,
            name if name.starts_with("refs/") => {
                full_ref(name)?;
                store.refs.get(name).cloned()
            }
            _ => Some(Oid::parse(rev)?),
        };
        Ok(id.filter(|id| matches!(store.objects.get(id), Some(Object::Commit(..)))))
    }

    fn check_ref_format(&self, refname: &str) -> Result<bool, GitError> {
        drop(self.begin("check_ref_format")?);
        Ok(valid_ref(refname))
    }

    fn update_refs(&self, updates: &[RefUpdate]) -> Result<UpdateRefsOutcome, GitError> {
        self.begin("update_refs")?.apply_refs(updates, None)
    }

    fn update_refs_labelled(
        &self, updates: &[RefUpdate], label: Option<&OperationLabel>,
    ) -> Result<UpdateRefsOutcome, GitError> {
        self.begin("update_refs_labelled")?.apply_refs(updates, label)
    }
}

fn valid_ref(name: &str) -> bool {
    name.contains('/') && !name.ends_with('.') && !name.contains("..") && !name.contains("@{")
        && !name.bytes().any(|b| b.is_ascii_control() || b" ~^:?*[\\".contains(&b))
        && name.split('/').all(valid_part)
}

fn valid_part(part: &str) -> bool {
    !part.is_empty() && !part.starts_with('.') && !part.ends_with(".lock")
}

pub(crate) fn full_ref(name: &str) -> Result<(), GitError> {
    wuji_types::check_full_ref_name(name)
        .map_err(|e| GitError::refusal(vec![], format!("{e}: {name}")))?;
    if !valid_ref(name) {
        return Err(GitError::refusal(vec![], format!("not a plain ref name: {name}")));
    }
    Ok(())
}
