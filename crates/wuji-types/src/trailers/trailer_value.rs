pub fn trailer_value<'a>(pairs: &'a [(String, String)], key: &str, old_key: &str) -> Option<&'a str> {
    let last = |wanted: &str| {
        pairs.iter().rev().find(|(k, _)| k.eq_ignore_ascii_case(wanted)).map(|(_, v)| v.as_str())
    };
    last(key).or_else(|| last(old_key))
}
