use crate::covered::covered;

pub(crate) fn in_cone(sparse: Option<&[String]>, path: &str) -> bool {
    let Some(paths) = sparse else { return true };
    let Some((parent, _)) = path.rsplit_once('/') else { return true };
    covered(Some(paths), path) || paths.iter().any(|listed| {
        listed.strip_prefix(parent).is_some_and(|rest| rest.starts_with('/'))
    })
}
