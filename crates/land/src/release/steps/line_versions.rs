use crate::release::policy::{parse_line_name, LineBranch, LineVersion};

pub(crate) fn line_versions(branches: &[LineBranch], names: &[&str]) -> Vec<LineVersion> {
    let mut versions: Vec<LineVersion> = names
        .iter()
        .flat_map(|name| branches.iter().filter_map(move |branch| parse_line_name(&branch.name, name)))
        .collect();
    versions.sort_by(|a, b| b.cmp(a));
    versions.dedup();
    versions
}
