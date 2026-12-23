use wuji_types::Oid;

/// An open request: its name, the commit it was cut from, and its tip, or its snapshot commit when its folder has
/// unsaved work. The caller picks which; join reads no folder records or snapshot refs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRequest {
    pub name: String,
    pub base: Oid,
    pub tip: Oid,
}
