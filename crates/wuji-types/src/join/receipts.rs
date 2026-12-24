use std::path::Path;

pub struct Receipts<'a>(pub &'a dyn Fn(&Path) -> bool);
