use wuji_types::Oid;

pub(crate) fn kept_ref(refname: &str, remote_id: &Oid) -> Option<String> {
    let (zone, request) = refname.strip_prefix("refs/heads/req/")?.split_once('/')?;
    if zone.is_empty() || request.is_empty() || request.contains('/') {
        return None;
    }
    Some(format!("refs/wuji/checkpoints/{zone}/{request}/{}", remote_id.as_str()))
}
