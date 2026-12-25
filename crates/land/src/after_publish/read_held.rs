use crate::after_publish::{choose_held, replay_record_ref, SquashOfRead};
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{AfterPublishError, Oid};

pub(crate) fn read_held<G: ?Sized + GitRefs + GitHistory>(
    git: &G,
    zone: &str,
    source: &Oid,
    tip: &Oid,
) -> Result<SquashOfRead, AfterPublishError> {
    let held = |commit: &Oid| git.is_ancestor(commit, tip).map_err(AfterPublishError::Git);
    let record = git.read_ref(&replay_record_ref(zone, source.as_str())).map_err(AfterPublishError::Git)?;
    let recorded = record.as_ref().map(|commit| held(commit).map(|is_held| (commit.clone(), is_held))).transpose()?;
    let source_held = match recorded {
        Some((_, true)) => None,
        _ => git.rev_parse(source.as_str()).map_err(AfterPublishError::Git)?.map(|_| held(source)).transpose()?,
    };
    Ok(SquashOfRead::Found { commit: source.clone(), held: choose_held(source, recorded, source_held) })
}
