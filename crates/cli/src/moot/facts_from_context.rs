//! facts_from_context: what the shell knew of a run, for its MOOT record (SPEC-cli 01, "The MOOT-aware mode").

use super::{args_zone_request, MootFacts};
use crate::shell::ShellContext;
use verbs::context::folder_record_of;

pub fn facts_from_context(context: &ShellContext) -> MootFacts {
    let (args_zone, args_request) = args_zone_request(context.args.verb.name, &context.args.rest);
    let folder = context.folder.as_ref();
    let record = folder.and_then(|folder| folder_record_of(folder).ok());
    MootFacts {
        repo: folder.map(|folder| folder.common.clone()),
        folder: folder.map(|folder| folder.toplevel.clone()),
        zone: record.map(|record| record.zone.clone()).or(args_zone),
        request: record.and_then(|record| record.request.clone()).or(args_request),
        actor: context.actor.clone(),
        config_moot: context.config.as_ref().map(|config| config.moot == Some(true)),
    }
}
