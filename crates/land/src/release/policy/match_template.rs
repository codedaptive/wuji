pub(crate) fn match_template(template: &str, name: &str, keys: &[&str]) -> Option<Vec<u64>> {
    let mut values = vec![None; keys.len()];
    if !matches(template, name, keys, &mut values) {
        return None;
    }
    values.into_iter().collect()
}

fn matches(template: &str, name: &str, keys: &[&str], values: &mut Vec<Option<u64>>) -> bool {
    if template.is_empty() {
        return name.is_empty();
    }
    let placeholder = keys.iter().position(|key| {
        template.strip_prefix('{').and_then(|rest| rest.strip_prefix(key)).is_some_and(|rest| rest.starts_with('}'))
    });
    let Some(index) = placeholder else {
        let width = template.chars().next().map_or(0, char::len_utf8);
        return name.starts_with(&template[..width]) && matches(&template[width..], &name[width..], keys, values);
    };
    let rest = &template[keys[index].len() + 2..];
    let digits = name.bytes().take_while(u8::is_ascii_digit).count();
    let widths = if name.starts_with('0') { 1..=digits.min(1) } else { 1..=digits };
    for width in widths {
        let Ok(value) = name[..width].parse::<u64>() else { continue };
        if values[index].is_some_and(|bound| bound != value) {
            continue;
        }
        let before = values[index];
        values[index] = Some(value);
        if matches(rest, &name[width..], keys, values) {
            return true;
        }
        values[index] = before;
    }
    false
}
