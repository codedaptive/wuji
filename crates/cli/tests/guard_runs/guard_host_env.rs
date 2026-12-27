use std::ffi::OsString;

const NAMES: [&str; 3] = ["WINDIR", "COMSPEC", "USERNAME"];

#[allow(non_camel_case_types)]
#[derive(Clone, Copy)]
pub struct GUARD_HOST_ENV;

impl IntoIterator for GUARD_HOST_ENV {
    type Item = (OsString, OsString);
    type IntoIter = std::vec::IntoIter<(OsString, OsString)>;
    fn into_iter(self) -> Self::IntoIter {
        NAMES.into_iter()
            .filter(|_| cfg!(windows))
            .filter_map(|name| std::env::var_os(name).map(|value| (OsString::from(name), value)))
            .collect::<Vec<_>>()
            .into_iter()
    }
}
