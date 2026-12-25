use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushPlan {
    pub kind: String,
    pub refname: String,
    pub tip: Oid,
    pub kept: Option<String>,
}
