use wuji_types::Oid;

/// The resolved blob's full hex followed by one newline.
pub(crate) fn encode_resolution(blob: &Oid) -> String {
    format!("{}\n", blob.as_str())
}
