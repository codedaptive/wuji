use wuji_types::{DiskReport, SkipKind, SkippedFolder};

use super::FolderHolds;

pub fn split_skipped(
    mut report: DiskReport,
    reads: Vec<Result<FolderHolds, SkipKind>>,
) -> (DiskReport, Vec<FolderHolds>) {
    let mut holds = Vec::new();
    for (folder, read) in std::mem::take(&mut report.folders).into_iter().zip(reads) {
        match read {
            Ok(held) => {
                report.folders.push(folder);
                holds.push(held);
            }
            Err(kind) => report.skipped.push(SkippedFolder {
                path: folder.path, record: folder.record, kind,
            }),
        }
    }
    (report, holds)
}
