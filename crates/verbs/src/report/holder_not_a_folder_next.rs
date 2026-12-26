use super::{Holder, OWN_NOT_A_FOLDER_NEXT};

impl Holder {
    pub fn not_a_folder_next(self) -> &'static str {
        match self {
            Holder::Request => OWN_NOT_A_FOLDER_NEXT,
            Holder::Checkout => "make the checkout again with ccwuji folder new",
        }
    }
}
