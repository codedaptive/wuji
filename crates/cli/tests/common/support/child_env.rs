use std::ffi::OsString;

const GIT: [(&str, &str); 2] = [("GIT_CONFIG_GLOBAL", "/dev/null"), ("GIT_CONFIG_NOSYSTEM", "1")];
const HOST: [&str; 2] = ["SystemRoot", "PATHEXT"];

#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
pub struct CHILD_ENV;

impl IntoIterator for CHILD_ENV {
    type Item = (OsString, OsString);
    type IntoIter = std::vec::IntoIter<(OsString, OsString)>;
    fn into_iter(self) -> Self::IntoIter {
        let git = GIT.iter().map(|(k, v)| (OsString::from(k), OsString::from(v)));
        let host = HOST.iter().filter_map(|k| std::env::var_os(k).map(|v| (OsString::from(k), v)));
        git.chain(host).collect::<Vec<_>>().into_iter()
    }
}
