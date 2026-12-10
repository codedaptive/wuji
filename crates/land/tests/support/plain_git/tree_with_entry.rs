//! A tree made with plain git, including one raw entry.

use super::oid_out::oid_out;
use gitio::{Git, Oid};

/// A tree holding `files` and one raw mktree entry.
#[allow(dead_code)]
pub fn tree_with_entry(git: &Git, files: &[(&str, &str)], entry: &str) -> Oid {
    let mut listing = String::new();
    for (name, content) in files {
        let blob = oid_out(git, &["hash-object", "-w", "--stdin"], content.as_bytes());
        listing.push_str(&format!("100644 blob {blob}\t{name}\n"));
    }
    listing.push_str(entry);
    listing.push('\n');
    oid_out(git, &["mktree"], listing.as_bytes())
}
