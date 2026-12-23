use wuji_types::PathKind;

pub(crate) fn cone_kind(index: Option<PathKind>, tree: Option<PathKind>) -> Option<PathKind> {
    match index {
        Some(PathKind::File) => Some(PathKind::File),
        _ => tree,
    }
}
