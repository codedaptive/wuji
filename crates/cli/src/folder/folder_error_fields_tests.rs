// codechi:test zut

use wuji_types::FolderError;
use verbs::report::OutValue;

use super::folder_error_fields;

#[test]
fn folder_error_fields_names_only_a_removed_folder() {
    let rows = [
        (FolderError::RemovedMeanwhile { folder: "/x/f".into() }, vec![("folder".into(), OutValue::Text("/x/f".into()))]),
        (FolderError::ZoneFolder { path: "/x/f".into(), zone: "core".into() }, vec![]),
    ];
    for (error, expected) in rows {
        assert_eq!(folder_error_fields(&error), expected, "{error:?}");
    }
}
