use land::PolicyRefusal;

use super::{bad_release_policy_next, no_release_policy_next};

pub(crate) fn policy_refusal_next(refusal: &PolicyRefusal) -> String {
    match refusal {
        PolicyRefusal::NoPolicy { branch, .. } => no_release_policy_next(branch),
        PolicyRefusal::BadPolicy { key, .. } => bad_release_policy_next(key),
    }
}
