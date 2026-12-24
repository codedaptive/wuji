// codechi:test zut
use super::NotFullRefName;

#[test]
fn not_full_ref_name() {
    assert_eq!(NotFullRefName.to_string(), "not a full ref name");
}
