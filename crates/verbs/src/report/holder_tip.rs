use super::Holder;

impl Holder {
    pub fn tip(self) -> &'static str {
        match self {
            Holder::Request => "the request tip",
            Holder::Checkout => "the checkout's tip",
        }
    }
}
