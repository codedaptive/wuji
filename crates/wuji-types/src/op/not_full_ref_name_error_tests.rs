// codechi:test zut
use super::NotFullRefName;

#[test]
fn not_full_ref_name_error() {
    let boxed: Box<dyn std::error::Error> = Box::new(NotFullRefName);
    assert_eq!(boxed.to_string(), "not a full ref name");
    assert!(boxed.source().is_none());
}
