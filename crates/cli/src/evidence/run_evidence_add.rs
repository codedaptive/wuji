use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::lock::locked_act;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_api::GitRepo;
use wuji_types::{is_evidence_detail, is_evidence_name, EvidenceEntry, EvidenceError, EvidenceRecord, LockName, Oid, RecordEvidenceAnswer};

use super::{evidence_add_report, evidence_error_report, read_evidence_file, resolve_evidence_target, EvidenceAddWords};
use crate::lock::{wait_notice, FOLDERS_WAIT_DEFAULT};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "evidence";

pub fn run_evidence_add(context: &ShellContext, cwd: &Path, words: &EvidenceAddWords) -> Report {
    let args = &context.args;
    let file = match words.file.as_deref().map(|path| read_evidence_file(cwd, path)).transpose() {
        Ok(file) => file,
        Err(reason) => return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json }),
    };
    let detail = words.detail.as_deref().unwrap_or_default();
    if !is_evidence_name(&words.name) {
        return evidence_error_report(&EvidenceError::BadName { name: words.name.clone() });
    }
    if !is_evidence_detail(detail) {
        return evidence_error_report(&EvidenceError::BadDetail { detail: detail.to_string() });
    }
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    with_op_log(&git, &common, |log| {
        note_recovered(locked_act(log, &LockName::Land, &key, FOLDERS_WAIT_DEFAULT, &wait_notice, VERB, || {
            let commit = resolve_evidence_target(&git, &words.target)?;
            let answer = land::record_evidence(&git, log, &words.name, &commit, &context.actor, detail, file.as_ref())
                .map_err(|error| evidence_error_report(&error))?;
            let read_back = match answer {
                RecordEvidenceAnswer::Differs { .. } => None,
                _ => read_back(&git, &commit, &words.name),
            };
            Ok(evidence_add_report(&answer, read_back.as_ref()))
        }))
    })
    .unwrap_or_else(|report| report)
}

/// The readable record named `name` among `commit`'s evidence; None when it cannot be read.
fn read_back(git: &Git, commit: &Oid, name: &str) -> Option<EvidenceRecord> {
    land::evidence_for(git, commit).ok()?.into_iter().find_map(|entry| match entry {
        EvidenceEntry::Record(record) if record.name == name => Some(record),
        _ => None,
    })
}
