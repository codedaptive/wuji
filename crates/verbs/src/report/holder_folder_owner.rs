use super::Holder;

impl Holder {
    pub fn folder_owner(self) -> &'static str {
        match self {
            Holder::Request => "this request's folder",
            Holder::Checkout => "this checkout's folder",
        }
    }
}
