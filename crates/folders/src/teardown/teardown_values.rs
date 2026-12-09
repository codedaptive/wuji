//! teardown_values: the intent values that name each folder a teardown removes (SPEC-folders WO-folders-8 "The
//! teardown's order", step 1).
//! Pure; teardown_values_tests covers it.

use super::{set_aside_path, Teardown};

/// For folder i of `folders` (1-based, in order): `folder.<i>` is its path, `folder.<i>.presence` is `present` or
/// `gone`; a present one with a set-aside name adds `folder.<i>.set_aside`, the path set_aside_path gives it; a gone
/// one adds `folder.<i>.record_volume`, `folder.<i>.ancestor` and `folder.<i>.ancestor_volume`, the evidence that
/// shows it gone. Volumes are decimal. apply_teardown_set_aside writes them in the op's records.
pub(crate) fn teardown_values(folders: &[Teardown]) -> Vec<(String, String)> {
    let mut values = Vec::new();
    for (i, folder) in folders.iter().enumerate() {
        let key = format!("folder.{}", i + 1);
        values.push((key.clone(), folder.path.display().to_string()));
        let Some(evidence) = &folder.gone else {
            values.push((format!("{key}.presence"), "present".to_string()));
            if let Some(name) = &folder.set_aside {
                let path = set_aside_path(&folder.path, name);
                values.push((format!("{key}.set_aside"), path.display().to_string()));
            }
            continue;
        };
        values.push((format!("{key}.presence"), "gone".to_string()));
        values.push((format!("{key}.record_volume"), evidence.record_volume.to_string()));
        values.push((format!("{key}.ancestor"), evidence.ancestor.display().to_string()));
        values.push((format!("{key}.ancestor_volume"), evidence.ancestor_volume.to_string()));
    }
    values
}
