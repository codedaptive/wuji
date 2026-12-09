//! packed_ref: the value git's packed-refs file holds for one ref. Tested by packed_ref_tests.

use gitio::Oid;

/// The oid of the first `<oid> SP <refname>` line of `file` (packed-refs' bytes, None when the file is absent or
/// could not be read) whose refname is exactly `refname`. The `#` header and `^<oid>` peel lines are skipped, as is
/// a line that does not read. Bytes that are not UTF-8 give None: the file cannot be read, so the guard fails closed.
pub(crate) fn packed_ref(file: Option<&[u8]>, refname: &str) -> Option<Oid> {
    std::str::from_utf8(file?)
        .ok()?
        .split('\n')
        .filter(|line| !line.starts_with('#') && !line.starts_with('^'))
        .filter_map(|line| line.split_once(' '))
        .filter(|(_, name)| *name == refname)
        .find_map(|(oid, _)| Oid::parse(oid).ok())
}
