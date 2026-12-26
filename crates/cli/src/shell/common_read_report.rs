use std::path::Path;

use verbs::context::{context_report, repository_error, repository_report, ContextError};
use verbs::report::{failure_report, folder_gone_report, Report};
use wuji_api::FileSystem;
use wuji_types::GitError;

use crate::args::{folder_sub_verb, FolderSub, ParsedArgs};
use crate::folder::given_folder;

pub(crate) fn common_read_report(args: &ParsedArgs, cwd: &Path, error: GitError, fs: &dyn FileSystem) -> Report {
    let verb = args.verb.name;
    let error = repository_error(cwd, error);
    let given = if verb == "folder" { given_folder(&args.rest) } else { None };
    match given {
        Some(path) => match &error {
            ContextError::Git(git) => {
                let own = cwd.join(path);
                if git.is_no_folder() == Some(own.as_path()) {
                    folder_gone_report(verb, &own, vec![])
                } else {
                    failure_report(verb, &git.to_string())
                }
            }
            _ if reads_folder_context(args) => context_report(verb, &error),
            _ => repository_report(verb, &error),
        },
        None if reads_folder_context(args) => {
            if matches!(fs.entry(cwd), Ok(None)) {
                folder_gone_report(verb, cwd, vec![])
            } else {
                context_report(verb, &error)
            }
        }
        None => repository_report(verb, &error),
    }
}

fn reads_folder_context(args: &ParsedArgs) -> bool {
    match args.verb.name {
        "snapshot" | "commit-files" => true,
        "folder" => matches!(
            folder_sub_verb(&args.rest),
            Ok(FolderSub::Attempts
                | FolderSub::Drop
                | FolderSub::Keep
                | FolderSub::Release
                | FolderSub::Widen
                | FolderSub::Narrow)
        ),
        _ => false,
    }
}
