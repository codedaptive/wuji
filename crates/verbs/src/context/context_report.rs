use wuji_types::FolderError;

use super::ContextError;
use crate::report::{failure_report, folder_gone_report, ExitCode, Report, OWN_NOT_A_FOLDER_NEXT};

const OWNER: &str = "whoever makes Wuji folders in this repository";

pub fn context_report(verb: &str, error: &ContextError) -> Report {
    match error {
        ContextError::NotARepository { error, .. } => Report {
            verb: verb.to_string(),
            exit: ExitCode::Usage,
            outcome: "not-a-repository".to_string(),
            lines: vec![error.to_string()],
            owner: Some("whoever ran this command".to_string()),
            next: "run it inside a Wuji folder".to_string(),
            fields: Vec::new(),
        },
        ContextError::NotAFolder { toplevel } => Report {
            verb: verb.to_string(),
            exit: ExitCode::Refused,
            outcome: "not-a-folder".to_string(),
            lines: vec![format!("{} is not a Wuji folder: the worktree has no Wuji record", toplevel.display())],
            owner: Some(OWNER.to_string()),
            next: OWN_NOT_A_FOLDER_NEXT.to_string(),
            fields: Vec::new(),
        },
        ContextError::Record(FolderError::Record { path, error }) => Report {
            verb: verb.to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                format!("the folder record {} is not one Wuji writes: {}", path.display(), error.reason),
                "nothing ran".to_string(),
            ],
            owner: Some(OWNER.to_string()),
            next: "ask whoever makes Wuji folders in this repository to make it again".to_string(),
            fields: Vec::new(),
        },
        ContextError::Record(other) => failure_report(verb, &other.to_string()),
        ContextError::Git(git) => match git.is_no_folder() {
            Some(folder) => folder_gone_report(verb, folder, Vec::new()),
            None => failure_report(verb, &git.to_string()),
        },
    }
}
