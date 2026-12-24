use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OriginEvidence {
    pub old: Option<Oid>,
    pub new: Oid,
    pub backward: bool,
    pub names: Vec<String>,
}
