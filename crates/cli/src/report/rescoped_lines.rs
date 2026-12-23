const CLAIMS: [&str; 2] = ["nothing ran", "nothing changed"];

pub(crate) fn rescoped_lines(mut lines: Vec<String>, scope: Option<&str>) -> Vec<String> {
    lines.retain_mut(|line| {
        let Some((head, tail)) = line.rsplit_once("; ") else {
            return scope.is_some() || !CLAIMS.contains(&line.as_str());
        };
        if CLAIMS.contains(&tail) {
            match scope {
                Some(scope) => line.replace_range(line.len() - tail.len().., scope),
                None => line.truncate(head.len()),
            }
        }
        true
    });
    lines
}
