//! teardown_values: the intent values that name each folder a teardown removes (SPEC-folders WO-folders-8 "The
//! teardown's order", step 1).
//! Pure; teardown_values_tests covers it.

use super::Teardown;

/// For folder i of `folders` (1-based, in order): `folder.<i>` is its path, `folder.<i>.presence` is `present` or
/// `gone`, and a gone one adds `folder.<i>.record_volume`, `folder.<i>.ancestor` and `folder.<i>.ancestor_volume`,
/// the evidence that shows it gone. Volumes are decimal. apply_teardown writes them in the op's records.
pub(crate) fn teardown_values(folders: &[Teardown]) -> Vec<(String, String)> {
    let mut values = Vec::new();
    for (i, folder) in folders.iter().enumerate() {
        let key = format!("folder.{}", i + 1);
        values.push((key.clone(), folder.path.display().to_string()));
        let Some(evidence) = &folder.gone else {
            values.push((format!("{key}.presence"), "present".to_string()));
            continue;
        };
        values.push((format!("{key}.presence"), "gone".to_string()));
        values.push((format!("{key}.record_volume"), evidence.record_volume.to_string()));
        values.push((format!("{key}.ancestor"), evidence.ancestor.display().to_string()));
        values.push((format!("{key}.ancestor_volume"), evidence.ancestor_volume.to_string()));
    }
    values
}
