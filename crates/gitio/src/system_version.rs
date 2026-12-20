#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SystemVersion {
    pub found: String,
    pub meets_write_floor: bool,
}
