use wuji_types::{landing_name, CheckoutRecord, FolderKind, FolderRecord, ListedRecord};

use super::branch_short_name;
use crate::args::{split_usage_forms, usage_report, UsageError, VerbKind, VerbSpec};
use crate::report::{ExitCode, Report};

const FROM_THE_RECORD: &str = "agent verbs take the actor from the folder record";

pub fn actor_for<'a>(
    verb: &VerbSpec,
    flag: Option<&str>,
    record: impl FnOnce() -> Result<&'a ListedRecord, Report>,
) -> Result<String, Report> {
    match (verb.kind, flag) {
        (VerbKind::Agent, _) => match record()? {
            ListedRecord::Folder(record) => agent_actor(verb, record, flag),
            ListedRecord::Checkout(record) => checkout_actor(verb, record, flag),
        },
        (VerbKind::Harness, Some(actor)) if !actor.is_empty() => Ok(actor.to_string()),
        (VerbKind::Harness, _) => Err(usage(verb, "--actor <name> is required")),
        (VerbKind::Hook, None) => Ok("git".to_string()),
        (VerbKind::Hook, Some(_)) => Err(usage(verb, "hook verbs are run by git and take no --actor")),
        (VerbKind::ReadOnly, _) | (VerbKind::Setup, None) => Ok(String::new()),
        (VerbKind::Setup, Some(_)) if verb.name == "config-relocate" => {
            Err(usage(verb, "config-relocate takes no --actor"))
        }
        (VerbKind::Setup, Some(_)) => Err(usage(verb, "install and uninstall take no --actor")),
    }
}

fn checkout_actor(verb: &VerbSpec, record: &CheckoutRecord, flag: Option<&str>) -> Result<String, Report> {
    match flag {
        Some(_) => Err(usage(verb, FROM_THE_RECORD)),
        None => Ok(branch_short_name(&record.branch).to_string()),
    }
}

fn agent_actor(verb: &VerbSpec, record: &FolderRecord, flag: Option<&str>) -> Result<String, Report> {
    let in_zone_folder = is_zone_folder(record);
    match flag {
        _ if verb.name == "resolve" && in_zone_folder => match flag {
            Some(actor) if !actor.is_empty() => Ok(actor.to_string()),
            _ => Err(Report {
                next: split_usage_forms(verb.usage).pop().unwrap_or_default(),
                ..usage(verb, "--actor <name> is required to resolve in a zone folder")
            }),
        },
        Some(_) => Err(usage(verb, FROM_THE_RECORD)),
        None if verb.name == "status" && in_zone_folder => Ok(String::new()),
        None => match &record.request {
            Some(request) => Ok(landing_name(&record.zone, Some(request))),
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
        owner: Some("the zone's coordinator".to_string()),
        next: format!("run ccwuji {verb} inside a request folder Wuji made"),
        fields: Vec::new(),
    }
}
