use crate::{folder_head_pair::folder_head_pair, impl_git_refs::full_ref, GitMemory};
use wuji_api::GitRemote;
use wuji_types::{FetchRefOutcome, GitError, Oid, OperationLabel, PushOutcome, PushRef};

impl GitRemote for GitMemory {
    fn fetch_ref(&self, remote: &str, src: &str, dst: &str) -> Result<FetchRefOutcome, GitError> {
        let local = self.begin("fetch_ref")?;
        full_ref(src)?;
        full_ref(dst)?;
        let peer = local.remote(remote, 128)?;
        drop(local);
        let source = peer.lock();
        let Some(id) = source.refs.get(src).cloned() else {
            return Ok(FetchRefOutcome::MissingSource);
        };
        let objects = source.reachable(Some(&id))?;
        drop(source);
        let mut local = self.lock();
        local.objects.extend(objects);
        local.refs.insert(dst.into(), id);
        Ok(FetchRefOutcome::Fetched)
    }

    fn ls_remote(&self, remote: &str, patterns: &[String]) -> Result<Vec<(Oid, String)>, GitError> {
        let local = self.begin("ls_remote")?;
        if patterns.iter().any(|pattern| pattern.starts_with('-')) {
            return Err(GitError::refusal(vec![], "option-like ref pattern"));
        }
        let peer = local.remote(remote, 128)?;
        drop(local);
        let source = peer.lock();
        let (_, tip) = folder_head_pair(&source.folder(&peer.top)?.head, &source.refs);
        let head = tip.as_ref().map(|id| ("HEAD", id));
        let refs = source.refs.iter().map(|(name, id)| (name.as_str(), id));
        Ok(head.into_iter().chain(refs)
            .filter(|(name, _)| patterns.is_empty() || patterns.iter().any(|pattern| {
                name.strip_suffix(pattern).is_some_and(|prefix| prefix.is_empty() || prefix.ends_with('/'))
            }))
            .map(|(name, id)| (id.clone(), name.into())).collect())
    }

    fn push_labelled(
        &self, remote: &str, refs: &[PushRef], label: Option<&OperationLabel>, atomic: bool,
    ) -> Result<Vec<PushOutcome>, GitError> {
        let local = self.begin("push_labelled")?;
        if refs.is_empty() {
            return Ok(vec![]);
        }
        let peer = local.remote(remote, 128)?;
        let mut packs = Vec::with_capacity(refs.len());
        for request in refs {
            full_ref(&request.refname)?;
            packs.push(local.reachable(request.new.as_ref()));
        }
        drop(local);
        let outcomes = peer.lock().receive_push(refs, packs, atomic)?;
        if outcomes.contains(&PushOutcome::Pushed) {
            self.lock().record_label(label);
        }
        Ok(outcomes)
    }

    fn remote_push_urls(&self, remote: &str) -> Result<Vec<String>, GitError> {
        let peer = self.begin("remote_push_urls")?.remote(remote, 2)?;
        Ok(vec![peer.top.to_string_lossy().into_owned()])
    }
}
