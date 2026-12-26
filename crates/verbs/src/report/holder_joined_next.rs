use super::Holder;

impl Holder {
    pub fn joined_next(self) -> &'static str {
        match self {
            Holder::Request => "nothing to do: the request is on the zone",
            Holder::Checkout => "nothing to do: the checkout is on its parent",
        }
    }
}
