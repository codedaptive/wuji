#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HotfixStep {
    Repeat,
    NotOnOrigin,
    Publish,
}
