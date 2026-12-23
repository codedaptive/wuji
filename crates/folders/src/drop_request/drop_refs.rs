use wuji_types::Oid;

pub(crate) struct DropRefs<'a> {
    pub(crate) branch: &'a str,
    pub(crate) tip: &'a Oid,
    pub(crate) snap: Option<(&'a str, &'a Oid)>,
    pub(crate) kept: &'a [(String, Oid)],
}
