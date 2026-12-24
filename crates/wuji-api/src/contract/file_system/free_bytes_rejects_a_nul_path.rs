use crate::contract::FileSystemOwner;
use std::io::ErrorKind;

pub fn free_bytes_rejects_a_nul_path<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let result = owner.file_system().free_bytes(&owner.root().join("invalid\0path"));
    assert_eq!(result.as_ref().err().map(|e| e.kind()), Some(ErrorKind::InvalidInput));
}
