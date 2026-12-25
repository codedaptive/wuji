use verbs::context::branch_short_name;
use verbs::report::{ExitCode, Report};
use wuji_types::{zone_is_valid, CheckoutRecord, LockName};

pub(crate) fn checkout_lock(verb: &str, record: &CheckoutRecord) -> Result<LockName, Report> {
    let parent = branch_short_name(&record.parent);
    if zone_is_valid(parent) {
        return Ok(LockName::Join(parent.to_string()));
    }
    Err(Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!("the parent branch {parent:?} cannot name a lock file; nothing ran")],
        owner: Some("whoever made this checkout".to_string()),
        next: "make the checkout from a parent branch named with letters, digits, '-', '_' and '.', not starting \
               with '.'"
            .to_string(),
        fields: Vec::new(),
    })
}
