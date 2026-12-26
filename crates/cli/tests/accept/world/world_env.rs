use std::ffi::{OsStr, OsString};
use std::path::Path;

pub fn world_env(root: &Path, tmp: &Path, path: &OsStr) -> Vec<(OsString, OsString)> {
    let fixed = [
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_ATTR_NOSYSTEM", "1"),
        ("LC_ALL", "C"),
        ("GIT_TERMINAL_PROMPT", "0"),
    ];
    let mut env = vec![
        (OsString::from("PATH"), path.to_os_string()),
        (OsString::from("HOME"), root.as_os_str().to_os_string()),
        (OsString::from("USERPROFILE"), root.as_os_str().to_os_string()),
        (OsString::from("TMPDIR"), tmp.as_os_str().to_os_string()),
        (OsString::from("TMP"), tmp.as_os_str().to_os_string()),
        (OsString::from("TEMP"), tmp.as_os_str().to_os_string()),
    ];
    env.extend(fixed.iter().map(|(key, value)| (OsString::from(key), OsString::from(value))));
    #[cfg(windows)]
    env.extend(std::env::var_os("SystemRoot").map(|value| (OsString::from("SystemRoot"), value)));
    env
}
