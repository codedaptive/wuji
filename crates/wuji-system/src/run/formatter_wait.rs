#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FormatterWait {
    Wait,
    Kill,
    Done,
}
