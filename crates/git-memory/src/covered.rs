pub(crate) fn covered(sparse: Option<&[String]>, path: &str) -> bool {
    sparse.is_none_or(|paths| paths.iter().any(|prefix| {
        path.strip_prefix(prefix).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }))
}
