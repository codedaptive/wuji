use wuji_types::Oid;

#[derive(Debug)]
pub(crate) struct RefMove {
    pub method: String,
    pub skip: usize,
    pub refname: String,
    pub to: Option<Oid>,
}
