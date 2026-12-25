use super::FolderSub;

pub fn folder_sub_verb(rest: &[String]) -> Result<FolderSub, String> {
    let Some(sub) = rest.first() else {
        return Err(
            "folder needs a sub-verb: new, zone, restart, request, remove, refresh, attempts, keep, drop, release, widen or narrow"
                .to_string(),
        );
    };
    match sub.as_str() {
        "new" => Ok(FolderSub::New),
        "zone" => Ok(FolderSub::Zone),
        "restart" => Ok(FolderSub::Restart),
        "request" => Ok(FolderSub::Request),
        "remove" => Ok(FolderSub::Remove),
        "refresh" => Ok(FolderSub::Refresh),
        "attempts" => Ok(FolderSub::Attempts),
        "keep" => Ok(FolderSub::Keep),
        "drop" => Ok(FolderSub::Drop),
        "release" => Ok(FolderSub::Release),
        "widen" => Ok(FolderSub::Widen),
        "narrow" => Ok(FolderSub::Narrow),
        other => Err(format!("unknown folder sub-verb {other:?}")),
    }
}
