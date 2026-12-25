#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AfterPush {
    AsBefore,
    AllSent,
    Changed { refname: String },
}
