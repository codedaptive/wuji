use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PolicyRefusal {
    NoPolicy { branch: String, commit: Oid },
    BadPolicy { key: String, rule: String },
}
