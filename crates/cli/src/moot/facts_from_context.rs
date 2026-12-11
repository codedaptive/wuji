//! facts_from_context: what the shell knew of a run, for its MOOT record (SPEC-cli 01, "The MOOT-aware mode").

use super::{args_zone_request, MootFacts};
use crate::shell::ShellContext;

/// `repo` the folder's common git dir and `folder` its top (both None without a folder); `zone` and `request` each
/// from the folder record when it has one, else from the verb's arguments (args_zone_request); `actor` the
/// context's; `config_moot` the loaded config's `moot`, an absent key read as Some(false) (None without a config).
pub fn facts_from_context(context: &ShellContext) -> MootFacts {
    let (args_zone, args_request) = args_zone_request(context.args.verb.name, &context.args.rest);
    let folder = context.folder.as_ref();
    MootFacts {
        repo: folder.map(|folder| folder.common.clone()),
        folder: folder.map(|folder| folder.toplevel.clone()),
        zone: folder.map(|folder| folder.record.zone.clone()).or(args_zone),
        request: folder.and_then(|folder| folder.record.request.clone()).or(args_request),
        actor: context.actor.clone(),
        config_moot: context.config.as_ref().map(|config| config.moot == Some(true)),
    }
}
