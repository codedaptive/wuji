use super::Holder;

impl Holder {
    pub fn branch(self) -> &'static str {
        match self {
            Holder::Request => "the request's branch",
            Holder::Checkout => "the checkout's branch",
        }
    }
}
