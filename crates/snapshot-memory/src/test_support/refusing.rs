use wuji_types::SaveRule;

pub(crate) fn refusing(pattern: &str) -> SaveRule {
    SaveRule { allowed: vec!["src".into()], named: vec![], refuse: vec![pattern.into()] }
}
