use crate::has_exec_bit::has_exec_bit;
use std::fs;
use std::path::Path;

pub(crate) fn runnable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file() && has_exec_bit(&m))
}
