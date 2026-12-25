use super::{FolderKind, FolderRecord};

pub(super) fn folder_text(record: &FolderRecord) -> String {
    match (record.kind, &record.request) {
        (FolderKind::Request, Some(request)) => {
            format!("the request folder for zone {}, request {request}", record.zone)
        }
        (FolderKind::Request, None) => format!("a request folder for zone {}", record.zone),
        (FolderKind::Attempt(k), Some(request)) => {
            format!("attempt {k}'s folder for zone {}, request {request}", record.zone)
        }
        (FolderKind::Attempt(k), None) => format!("attempt {k}'s folder for zone {}", record.zone),
        (FolderKind::Zone, _) => format!("the zone folder for zone {}", record.zone),
    }
}
