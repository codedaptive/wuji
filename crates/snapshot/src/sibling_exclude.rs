use crate::sibling_step::SiblingStep;
use wuji_types::Exclude;

pub(crate) fn sibling_exclude(named: &[Vec<String>], parts: &[String], is_folder: bool) -> SiblingStep {
    let rules = [".git", ".gitignore", ".gitattributes", ".gitmodules"];
    if parts.last().is_some_and(|name| rules.iter().any(|rule| name.eq_ignore_ascii_case(rule))) {
        return SiblingStep::Keep;
    }
    let matches = |run: &[String]| parts.iter().zip(run).all(|(a, b)| same_part(a, b));
    if named.iter().any(|path| path.len() == parts.len() && matches(path)) {
        return SiblingStep::Keep;
    }
    if named.iter().any(|path| path.len() > parts.len() && matches(path)) {
        return if is_folder { SiblingStep::List } else { SiblingStep::Keep };
    }
    if !is_folder {
        return SiblingStep::Exclude(Exclude::Path(parts.join("/")));
    }
    if named.iter().any(|path| path.windows(parts.len()).any(matches)) {
        return SiblingStep::List;
    }
    SiblingStep::Exclude(Exclude::Folder(parts.join("/")))
}

fn same_part(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b) || (!a.is_ascii() && !b.is_ascii())
}
