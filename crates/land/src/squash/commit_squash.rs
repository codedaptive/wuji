use crate::squash::{
    caller_squash_message, choose_change_id, hooked_squash_commit, same_squash, squash_trailer_pairs, NewSquash,
    SquashInputs, SquashStep,
};
use wuji_api::{GitFolder, GitObjects, LogOps};
use wuji_types::{HookedCommitSquashError, Squash, SquashAnswer, SquashError};

pub(crate) fn commit_squash<G: ?Sized + GitObjects + GitFolder, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    inputs: SquashInputs<'_>,
) -> Result<SquashStep, HookedCommitSquashError> {
    let SquashInputs { tree, origin, zone, refname, prior, groups, source, message, request } = inputs;
    let change_id = match choose_change_id(prior.as_ref()) {
        Some(id) => id,
        None => log.new_change_id().map_err(SquashError::ChangeId)?,
    };
    let trailers = squash_trailer_pairs(&change_id, zone, &source, request);
    let caller_trailers = match message {
        Some(text) => git.trailers(text).map_err(SquashError::Git)?,
        None => Vec::new(),
    };
    let composed = git
        .with_trailers(&caller_squash_message(zone, &groups, message, &caller_trailers), &trailers)
        .map_err(SquashError::Git)?;
    let requests: Vec<String> = groups.into_iter().map(|group| group.request).collect();
    let (commit, hooked) = hooked_squash_commit(git, &tree, origin, &composed, &trailers, &requests)?;
    if let Some(prior) = prior.as_ref().filter(|prior| same_squash(&prior.info, &tree, origin, &hooked)) {
        let same = Squash { commit: prior.commit.clone(), change_id, source, requests };
        return Ok(SquashStep::Answered(SquashAnswer::Same(same)));
    }
    let squash = Squash { commit, change_id, source, requests };
    Ok(SquashStep::New(NewSquash { refname, prior: prior.map(|prior| prior.commit), squash }))
}
