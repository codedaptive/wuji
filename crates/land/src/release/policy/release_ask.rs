use super::LineVersion;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseAsk {
    Feature,
    Major,
    Version(LineVersion),
}
