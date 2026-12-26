use super::Holder;

impl Holder {
    pub fn overseer(self) -> &'static str {
        match self {
            Holder::Request => "the zone's coordinator",
            Holder::Checkout => "whoever made this checkout",
        }
    }
}
