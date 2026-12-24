use wuji_types::Oid;

pub(crate) fn packed_ref(file: Option<&[u8]>, refname: &str) -> Option<Oid> {
    std::str::from_utf8(file?)
        .ok()?
        .split('\n')
        .filter(|line| !line.starts_with('#') && !line.starts_with('^'))
        .filter_map(|line| line.split_once(' '))
        .filter(|(_, name)| *name == refname)
        .find_map(|(oid, _)| Oid::parse(oid).ok())
}
