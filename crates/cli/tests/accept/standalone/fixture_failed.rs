use crate::report::Checks;
use super::case_titles::case_titles;

pub fn fixture_failed(checks: &mut Checks) {
    for (n, title) in case_titles() {
        checks.check(&format!("case {n}: {title}"), false, "not made: the repository was not made");
    }
}
