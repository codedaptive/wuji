use wuji_types::Exclude;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SiblingStep {
    Keep,
    List,
    Exclude(Exclude),
}
