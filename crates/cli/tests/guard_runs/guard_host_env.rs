use std::ffi::OsString;

#[derive(Clone, Copy)]
pub struct GuardHostEnv;

impl IntoIterator for GuardHostEnv {
    type Item = (OsString, OsString);
    type IntoIter = std::vec::IntoIter<(OsString, OsString)>;
    fn into_iter(self) -> Self::IntoIter {
        if !cfg!(windows) {
            return Vec::new().into_iter();
        }
        std::env::vars_os()
            .filter(|(name, _)| {
                let key = name.to_string_lossy().to_ascii_uppercase();
                !key.starts_with('=') && !key.starts_with("GIT_") && !key.starts_with("WUJI_")
                    && !matches!(key.as_str(),
                        "HOME" | "USERPROFILE" | "TMP" | "TEMP" | "TMPDIR" | "PATH"
                        | "CODETEAM_SESSION" | "SYSTEMROOT" | "PATHEXT")
            })
            .collect::<Vec<_>>()
            .into_iter()
    }
}
