use wuji_types::{ListedRecord, SkipKind, SkippedFolder, UnsavedCounts};

use super::disk_report_tests::{disk, gone};
use super::{split_skipped, FolderHolds, JoinedAnswer};

#[test]
fn reads_keep_holds_aligned_and_append_skips_after_listing_skips() {
    let mut report = disk(0);
    let mut last = report.folders[1].clone();
    last.path = "/w/fix-2".into();
    let ListedRecord::Folder(record) = &mut last.record else { panic!("disk() lists a request folder second") };
    record.request = Some("fix-2".into());
    report.folders.push(last);
    report.skipped.push(gone());
    let held = |joined| FolderHolds { unsaved: UnsavedCounts::default(), joined };
    let a = held(JoinedAnswer::ZoneFolder);
    let b = held(JoinedAnswer::Joined);
    let c = held(JoinedAnswer::NotJoined);
    let away = SkipKind::Unreachable { why: "not mounted".into() };
    let skip = |i: usize| SkippedFolder {
        path: report.folders[i].path.clone(),
        record: report.folders[i].record.clone(),
        kind: away.clone(),
    };
    let mut middle = report.clone();
    middle.folders.remove(1);
    middle.skipped.push(skip(1));
    let mut all = report.clone();
    all.folders.clear();
    all.skipped.extend([skip(0), skip(1), skip(2)]);
    for (reads, expected, holds) in [
        (vec![Ok(a.clone()), Err(away.clone()), Ok(c.clone())], middle, vec![a.clone(), c.clone()]),
        (vec![Ok(a.clone()), Ok(b.clone()), Ok(c.clone())], report.clone(), vec![a, b, c]),
        (vec![Err(away); 3], all, vec![]),
    ] {
        assert_eq!(split_skipped(report.clone(), reads), (expected, holds));
    }
}
