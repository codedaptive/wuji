// codechi:test zut
use crate::Memory;
use std::sync::Arc;
use std::path::Path;
use wuji_api::FileSystem;
#[test]
fn default_is_shareable() {
    let files: Arc<dyn FileSystem + Send + Sync> = Arc::new(Memory::default());
    assert_eq!(files.entry(Path::new("/missing")).unwrap(), None);
}
