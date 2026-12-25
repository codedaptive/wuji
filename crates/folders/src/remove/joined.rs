use wuji_types::ContentOn;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Joined {
    Contained,
    ByContent(ContentOn),
    Merged,
    Recorded(Option<ContentOn>),
}
