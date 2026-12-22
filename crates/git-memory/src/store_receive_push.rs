use crate::{object::Object, remote_push_outcome::remote_push_outcome, store::Store};
use std::collections::BTreeMap;
use wuji_types::{GitError, Oid, PushOutcome, PushRef, PushRefusal};

impl Store {
    pub(crate) fn receive_push(
        &mut self, refs: &[PushRef], packs: Vec<Result<BTreeMap<Oid, Object>, GitError>>, atomic: bool,
    ) -> Result<Vec<PushOutcome>, GitError> {
        let mut outcomes = Vec::with_capacity(refs.len());
        let mut pending = Vec::new();
        for (request, pack) in refs.iter().zip(packs) {
            let current = self.refs.get(&request.refname);
            let reachable_old = current.and_then(|id| pack.as_ref().ok()?.get(id));
            let outcome = remote_push_outcome(current, request, reachable_old);
            if outcome == PushOutcome::Pushed {
                pending.push((request, pack?));
            }
            outcomes.push(outcome);
        }
        if atomic && outcomes.iter().any(|result| matches!(result, PushOutcome::Refused(_))) {
            for result in &mut outcomes {
                if *result == PushOutcome::Pushed {
                    *result = PushOutcome::Refused(PushRefusal::Other("atomic push failed".into()));
                }
            }
            return Ok(outcomes);
        }
        for (request, pack) in pending {
            if let Some(id) = &request.new {
                self.objects.extend(pack);
                self.refs.insert(request.refname.clone(), id.clone());
            } else {
                self.refs.remove(&request.refname);
            }
        }
        Ok(outcomes)
    }
}
