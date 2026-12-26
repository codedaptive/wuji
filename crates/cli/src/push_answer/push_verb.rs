use verbs::report::Holder;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PushVerb<'a> {
    SavePush { holder: Holder },
    Push { branch: &'a str },
}
