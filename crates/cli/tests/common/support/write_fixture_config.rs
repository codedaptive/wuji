use std::path::Path;
use super::{write_fixture_flags, Config};

pub fn write_fixture_config(root: &Path, config: &Config) -> Result<(), String> {
    write_fixture_flags(root, config, &[])
}
