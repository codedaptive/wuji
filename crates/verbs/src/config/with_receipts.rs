use std::path::Path;

use wuji_types::{refusing_pattern, Receipts};

use super::Config;

pub fn with_receipts<T>(config: &Config, act: impl FnOnce(&Receipts) -> T) -> T {
    let patterns = config.receipts.as_deref().unwrap_or_default();
    let matches = |path: &Path| refusing_pattern(patterns, path).is_some();
    act(&Receipts(&matches))
}
