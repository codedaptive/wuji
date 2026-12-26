use verbs::report::{failure_report, Report};
use wuji_types::{snapshot_ref_name, GitError, SnapshotTarget};

pub(crate) fn checkout_snapshot_ref(
    target: &SnapshotTarget,
    verb: &str,
    check_ref_format: impl FnOnce(&str) -> Result<bool, GitError>,
) -> Result<String, Report> {
    let name = snapshot_ref_name(target).map_err(|error| failure_report(verb, &error.to_string()))?;
    match check_ref_format(&name) {
        Ok(true) => Ok(name),
        Ok(false) => Err(failure_report(verb, &format!("{name} is not a valid ref name"))),
        Err(error) => Err(failure_report(verb, &error.to_string())),
    }
}
