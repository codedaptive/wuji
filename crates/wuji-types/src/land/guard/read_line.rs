pub(crate) fn read_line<const N: usize>(line: &str) -> Option<[&str; N]> {
    let fields: [&str; N] = line.split(' ').collect::<Vec<_>>().try_into().ok()?;
    fields.iter().all(|f| !f.is_empty()).then_some(fields)
}
