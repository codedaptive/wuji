use verbs::report::Report;
use wuji_types::RefusedPath;

use super::paths_refused_report;

const NEXT: &str = "ccwuji save \"<sentence>\" --path <path> to save it as it is, or take it out of the folder";

pub(crate) fn checkout_paths_refused_report(paths: &[RefusedPath], moved: Option<&str>) -> Report {
    Report {
        owner: Some("this checkout".to_string()),
        next: NEXT.to_string(),
        ..paths_refused_report("save", paths, moved)
    }
}
