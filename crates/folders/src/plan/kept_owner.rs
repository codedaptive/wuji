#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum KeptOwner {
    Request { zone: String, request: String },
    Zone { zone: String },
    Checkout { branch: String },
}
