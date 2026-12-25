#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PushVerb<'a> {
    SavePush,
    Push { branch: &'a str },
}
