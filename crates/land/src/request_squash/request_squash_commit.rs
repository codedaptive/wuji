use crate::squash::{
    commit_squash, commit_subject, request_squash_ref, HookedCommitSquashError, PriorSquash, SquashError,
    SquashInputs, SquashRequest, SquashStep,
};
use wuji_api::{GitFolder, GitObjects, LogOps};
use wuji_types::Oid;

#[allow(clippy::too_many_arguments)]
pub(crate) fn request_squash_commit<G: ?Sized + GitObjects + GitFolder, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    (zone, request): (&str, &str),
    (origin, running): (&Oid, &Oid),
    taken: &[Oid],
    source: &Oid,
    prior: Option<PriorSquash>,
    message: Option<&str>,
) -> Result<SquashStep, HookedCommitSquashError> {
    let tree = git.commit_info(running).map_err(SquashError::Git)?.tree;
    let subjects = taken
        .iter()
        .map(|commit| git.commit_info(commit).map(|info| commit_subject(&info.message)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(SquashError::Git)?;
    commit_squash(
        git,
        log,
        SquashInputs {
            tree,
            origin,
            zone,
            refname: request_squash_ref(zone, request),
            prior,
            groups: vec![SquashRequest { request: request.to_string(), subjects }],
            source: source.clone(),
            message,
            request: Some(request),
        },
    )
}
