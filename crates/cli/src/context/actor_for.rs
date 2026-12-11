//! Who a verb acts as: an agent verb's request, a harness verb's --actor, "git" for a hook verb, or nobody for a
//! read-only or setup verb.

use folders::{FolderKind, FolderRecord};

use crate::args::{split_usage_forms, usage_report, UsageError, VerbKind, VerbSpec};
use crate::report::{ExitCode, Report};

/// Agent verbs read their folder's record through `record`, first, so its error is the report before any --actor
/// check; no other kind calls it. They act as "<zone>/<request>" from the record and refuse --actor (usage, exit 2).
/// In a zone folder, status acts as nobody ("") and refuses --actor as every agent verb does, and resolve acts as
/// --actor, which it requires there (usage, exit 2, whose next step is its usage's zone form), since its op is the
/// zone coordinator's; every other agent verb there is refused (exit 3) naming the folder's zone and saying to run
/// the verb in a request folder, or is usage when given --actor. Harness verbs act as --actor, which they require
/// (usage, exit 2). Hook verbs, run by git, act as "git" and refuse --actor (usage, exit 2). Read-only verbs act as
/// nobody (""): a --actor the verb takes (log's) is a filter it reads, not who it acts as; run_stats refuses it.
/// Setup verbs (install, uninstall; help never gets here) act as nobody ("") and refuse --actor (usage, exit 2).
/// Every other usage report's next step is `verb`'s own usage line.
pub fn actor_for<'a>(
    verb: &VerbSpec,
    flag: Option<&str>,
    record: impl FnOnce() -> Result<&'a FolderRecord, Report>,
) -> Result<String, Report> {
    match (verb.kind, flag) {
        (VerbKind::Agent, _) => agent_actor(verb, record()?, flag),
        (VerbKind::Harness, Some(actor)) if !actor.is_empty() => Ok(actor.to_string()),
        (VerbKind::Harness, _) => Err(usage(verb, "--actor <name> is required")),
        (VerbKind::Hook, None) => Ok("git".to_string()),
        (VerbKind::Hook, Some(_)) => Err(usage(verb, "hook verbs are run by git and take no --actor")),
        (VerbKind::ReadOnly, _) | (VerbKind::Setup, None) => Ok(String::new()),
        (VerbKind::Setup, Some(_)) => Err(usage(verb, "install and uninstall take no --actor")),
    }
}

fn agent_actor(verb: &VerbSpec, record: &FolderRecord, flag: Option<&str>) -> Result<String, Report> {
    let in_zone_folder = is_zone_folder(record);
    match flag {
        _ if verb.name == "resolve" && in_zone_folder => match flag {
            Some(actor) if !actor.is_empty() => Ok(actor.to_string()),
            _ => Err(Report {
                // The zone form: the last line split_usage_forms gives of the table's usage, as `ccwuji resolve
                // --help` prints it, so the form is written once. The splitter always gives a line; the empty default
                // is never taken.
                next: split_usage_forms(verb.usage).pop().unwrap_or_default(),
                ..usage(verb, "--actor <name> is required to resolve in a zone folder")
            }),
        },
        Some(_) => Err(usage(verb, "agent verbs take the actor from the folder record")),
        None if verb.name == "status" && in_zone_folder => Ok(String::new()),
        None => match &record.request {
            Some(request) => Ok(format!("{}/{request}", record.zone)),
            None => Err(not_a_request_folder(verb.name, &record.zone)),
        },
    }
}

fn usage(verb: &VerbSpec, reason: &str) -> Report {
    Report {
        next: verb.usage.to_string(),
        ..usage_report(&UsageError { verb: Some(verb.name.to_string()), reason: reason.to_string(), json: false })
    }
}

fn is_zone_folder(record: &FolderRecord) -> bool {
    matches!(record, FolderRecord { kind: FolderKind::Zone, request: None, .. })
}

fn not_a_request_folder(verb: &str, zone: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!("this is a zone folder (zone {zone}): agent verbs run in a request folder"),
            "nothing ran".to_string(),
        ],
        owner: Some("the harness that makes Wuji folders".to_string()),
        next: format!("run ccwuji {verb} inside a request folder Wuji made"),
        fields: Vec::new(),
    }
}
