use crate::savings::Savings;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutValue {
    Text(String),
    Number(u64),
    Bool(bool),
    Null,
    Texts(Vec<String>),
    Raw(Vec<String>),
    List(Vec<OutValue>),
    Object(Vec<(String, OutValue)>),
    Saved(Savings),
}
