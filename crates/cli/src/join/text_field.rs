use verbs::report::OutValue;

pub(crate) fn text_field(name: &str, value: impl ToString) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}
