// codechi:test zut
use crate::Memory;
use std::path::Path;
use std::io::ErrorKind;

#[test]
fn set_entropy() {
    let memory = Memory::new(Path::new("repo/common"));
    let source = memory.store().entropy;
    let mut bytes = [0; 3];
    memory.set_entropy(Ok(vec![7, 8, 9]));
    source.fill(&mut bytes).unwrap();
    assert_eq!(bytes, [7, 8, 9]);
    source.fill(&mut bytes).unwrap();
    assert_ne!(bytes, [7, 8, 9]);
    memory.set_entropy(Err(ErrorKind::PermissionDenied.into()));
    assert_eq!(source.fill(&mut bytes).unwrap_err().kind(), ErrorKind::PermissionDenied);
    assert!(source.fill(&mut bytes).is_ok());
}
