//! AmpleFreeDisk: the free-space answer for fixture folders the tests make in-process. Every fixture's floor is 0, so
//! any answer passes it, and these fixtures need no system query (folders' SystemFreeDisk reads the volume's available
//! capacity for important usage on macOS). The ccwuji binary under test keeps SystemFreeDisk.
use folders::FreeDisk;
use std::path::Path;

pub struct AmpleFreeDisk;

impl FreeDisk for AmpleFreeDisk {
    fn free_bytes(&self, _path: &Path) -> Result<u64, String> { Ok(1 << 50) }
}
