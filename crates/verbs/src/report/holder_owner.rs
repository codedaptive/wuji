use super::Holder;

impl Holder {
    pub fn owner(self) -> &'static str {
        match self {
            Holder::Request => "this request",
            Holder::Checkout => "this checkout",
        }
    }
}
