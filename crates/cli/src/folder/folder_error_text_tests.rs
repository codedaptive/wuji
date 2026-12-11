//! folder_error_text: folder_error_why's lines joined with "; " (NotSaved without folders' "next step", ZoneFolder's
//! two lines), and folders' Display for DiskProbe, which folder_error_why gives no line.

use std::path::PathBuf;

use folders::FolderError;

use super::folder_error_text;

#[test]
fn folder_error_text_joins_the_why_lines_or_falls_back_to_display() {
    let rows = [
        (FolderError::NotSaved { path: PathBuf::from("/w/fix-1") }, "/w/fix-1 holds work that is not saved"),
        (
            FolderError::ZoneFolder { path: PathBuf::from("/w/zone-core"), zone: "core".to_string() },
            "/w/zone-core is the zone folder of zone core; nothing changed",
        ),
        (
            FolderError::DiskProbe { path: PathBuf::from("/wt"), reason: "the system gave no figure".to_string() },
            "cannot read free disk at /wt: the system gave no figure",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(folder_error_text(&error), expected, "{error:?}");
    }
}
