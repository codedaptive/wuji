use crate::join::RequestRun;
use verbs::report::{failure_report, git_folder_gone, Report};
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::GitError;

const VERB: &str = "undo";

pub(super) fn set_index_to_branch(run: &RequestRun, earlier: &[String]) -> Result<(), Report> {
    let folder = &run.folder.toplevel;
    let failed = |error: GitError| {
        git_folder_gone(VERB, &error, folder, earlier.to_vec()).unwrap_or_else(|| {
            failure_report(VERB, "git failed while setting the folder's index to its branch's tree")
        })
    };
    let Some(commit) = run.git.read_ref(&run.request_ref).map_err(failed)? else {
        return Err(failure_report(VERB, &format!("{} is gone, so the folder's index was not set", run.request_ref)));
    };
    let tree = run.git.commit_info(&commit).map_err(failed)?.tree;
    run.git.set_index(folder, &tree).map_err(failed)
}
