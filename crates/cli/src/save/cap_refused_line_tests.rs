// codechi:test rit
use std::path::PathBuf;

use wuji_types::RefusedFile;

use super::cap_refused_line;

#[test]
fn cap_refused_line_names_the_path_its_size_and_the_cap() {
    let file = RefusedFile { path: PathBuf::from("data/big.bin"), size: 2_000_000, cap: 1_048_576 };
    assert_eq!(cap_refused_line(&file), "not saved: data/big.bin is 2000000 bytes, over the size cap of 1048576 bytes");
}
