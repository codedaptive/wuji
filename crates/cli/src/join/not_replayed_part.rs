use wuji_types::Oid;

use verbs::report::OutValue;

pub(crate) fn not_replayed_part(not_replayed: &[Oid]) -> (Vec<String>, Option<(String, OutValue)>) {
    let lines = not_replayed
        .iter()
        .map(|commit| format!("{} not replayed: a bridge merge keeps it as a partner's commit", commit.short_id()))
        .collect();
    let field = (!not_replayed.is_empty()).then(|| {
        ("not_replayed".to_string(), OutValue::Texts(not_replayed.iter().map(ToString::to_string).collect()))
    });
    (lines, field)
}
