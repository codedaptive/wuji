mod install_merge_toml;
mod legacy_merge_toml_path;
mod merge_config_file;
mod merge_toml_document;
mod merge_toml_pairs;
mod read_legacy_merge_toml;
mod read_merge_toml;
mod relocate_merge_toml;
mod run_config_relocate;
mod select_merge_toml;

#[cfg(test)]
mod merge_toml_pairs_tests;
#[cfg(test)]
mod select_merge_toml_tests;

use install_merge_toml::install_merge_toml;
use legacy_merge_toml_path::legacy_merge_toml_path;
use merge_toml_document::merge_toml_document;
use merge_toml_pairs::merge_toml_pairs;
use read_legacy_merge_toml::read_legacy_merge_toml;
use relocate_merge_toml::relocate_merge_toml;
use select_merge_toml::select_merge_toml;

pub(crate) use merge_config_file::merge_config_file;
pub(crate) use read_merge_toml::read_merge_toml;
pub(crate) use run_config_relocate::run_config_relocate;
