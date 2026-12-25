use super::PushFacts;
use verbs::report::OutValue;
use crate::save::saved_part;

pub fn push_fields(facts: &PushFacts) -> Vec<(String, OutValue)> {
    let text = |value: Option<String>| value.map_or(OutValue::Null, OutValue::Text);
    vec![
        ("saved".to_string(), saved_part(&facts.saved).1),
        ("commit".to_string(), text(facts.commit.as_ref().map(ToString::to_string))),
        ("remote".to_string(), text(facts.remote.clone())),
        ("ref".to_string(), text(facts.refname.clone())),
        ("remote_commit".to_string(), text(facts.remote_commit.as_ref().map(ToString::to_string))),
        ("unsaved".to_string(), OutValue::Texts(facts.unsaved.clone())),
        ("kept".to_string(), text(facts.kept.clone())),
        ("reason".to_string(), text(facts.reason.clone())),
    ]
}
