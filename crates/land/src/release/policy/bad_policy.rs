use super::PolicyRefusal;

pub(crate) fn bad_policy(key: impl Into<String>, rule: impl Into<String>) -> PolicyRefusal {
    PolicyRefusal::BadPolicy { key: key.into(), rule: rule.into() }
}
