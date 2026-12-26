use super::{zone_paths, Config, ZoneConfig};
use std::collections::BTreeMap;

pub(super) fn main_config() -> Config {
    Config { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
        zones: BTreeMap::from([("core".into(), ZoneConfig { paths: zone_paths() })]), root_files: vec!["root.txt".into()],
        build_dirs: vec!["d/".into()], cap_bytes: wuji_types::DEFAULT_SIZE_CAP, floor_bytes: 0, formatter: None }
}
