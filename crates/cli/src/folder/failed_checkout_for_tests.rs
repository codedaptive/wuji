// codechi:test zut
use std::path::Path;

pub(super) fn failed_checkout(k: u32, why: &str) -> String {
    let folder = Path::new("/work/tries").join(format!("try-{k}"));
    format!("the attempt folder {} was made, but its checkout failed: {why}", folder.display())
}
