use crate::covered::covered;

pub(crate) fn in_cone(sparse: &[String], path: &str) -> bool {
    !path.contains('/') || covered(Some(sparse), path)
}
