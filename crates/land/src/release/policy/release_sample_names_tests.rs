use super::release_sample_names::release_sample_names;

#[test]
fn release_sample_names_rows() {
    assert_eq!(release_sample_names(), ["develop-candidate", "develop-only"]);
}
