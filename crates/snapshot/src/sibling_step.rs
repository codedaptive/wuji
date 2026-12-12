use gitio::Exclude;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SiblingStep {
    Keep,
    List,
    Exclude(Exclude),
}
