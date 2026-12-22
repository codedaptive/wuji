pub(crate) fn scoped_lines(lines: Vec<String>, did_not_run: &str) -> Vec<String> {
    lines
        .into_iter()
        .map(|line| match line.strip_suffix("; nothing ran") {
            Some(head) => format!("{head}; {did_not_run}"),
            None => line,
        })
        .collect()
}
