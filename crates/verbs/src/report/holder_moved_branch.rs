use super::Holder;

impl Holder {
    pub fn moved_branch(self) -> &'static str {
        match self {
            Holder::Request => "the request branch",
            Holder::Checkout => "the checkout's branch",
        }
    }
}
