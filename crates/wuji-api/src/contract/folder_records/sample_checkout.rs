use wuji_types::{CheckoutRecord, Oid};

pub(crate) fn sample_checkout(base: Oid) -> CheckoutRecord {
    CheckoutRecord {
        branch: "c1".into(),
        parent: "red".into(),
        base,
        paths: vec!["src".into()],
        actor: "a".into(),
    }
}
