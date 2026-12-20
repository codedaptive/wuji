#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushRefusal {
    StaleLease,
    NonFastForward,
    Hook,
    Other(String),
}
