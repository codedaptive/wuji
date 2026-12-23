use std::{cell::Cell, sync::Arc};
use system_memory::Memory;

pub struct FirstEntryHook {
    pub(super) files: Arc<Memory>,
    pub(super) action: Cell<Option<Box<dyn FnOnce(&Memory)>>>,
}
