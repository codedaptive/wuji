#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Wild {
    Match,
    NoMatch,
    AbortAll,
    AbortToStarStar,
}
