use wuji_types::{write_json_string, write_json_strings};

use super::Config;

pub fn encode_config(config: &Config) -> String {
    let mut out = String::from("{");
    for (key, name) in [
        ("origin_branch", &config.origin_branch),
        ("integration_branch", &config.integration_branch),
        ("remote", &config.remote),
    ] {
        if let Some(name) = name {
            out.push_str(&format!("\"{key}\":"));
            write_json_string(&mut out, name);
            out.push(',');
        }
    }
    out.push_str("\"zones\":{");
    for (i, (name, zone)) in config.zones.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write_json_string(&mut out, name);
        out.push_str(":{\"paths\":");
        write_json_strings(&mut out, &zone.paths);
        out.push('}');
    }
    out.push_str("},\"root_files\":");
    write_json_strings(&mut out, &config.root_files);
    out.push_str(",\"build_dirs\":");
    write_json_strings(&mut out, &config.build_dirs);
    out.push_str(&format!(",\"cap_bytes\":{},\"floor_bytes\":{},\"formatter\":", config.cap_bytes, config.floor_bytes));
    match &config.formatter {
        Some(formatter) => {
            out.push_str("{\"command\":");
            write_json_strings(&mut out, &formatter.command);
            out.push_str(&format!(",\"timeout_seconds\":{}}}", formatter.timeout_seconds));
        }
        None => out.push_str("null"),
    }
    if let Some(evidence) = &config.evidence {
        out.push_str(",\"evidence\":{\"land\":");
        write_json_strings(&mut out, &evidence.land);
        out.push_str(",\"publish\":");
        write_json_strings(&mut out, &evidence.publish);
        if let Some(hotfix) = &config.hotfix {
            out.push_str(",\"hotfix\":");
            write_json_strings(&mut out, &hotfix.names);
        }
        out.push('}');
    }
    if let Some(patterns) = &config.save_refuse {
        out.push_str(",\"save_refuse\":");
        write_json_strings(&mut out, patterns);
    }
    if let Some(patterns) = &config.receipts {
        out.push_str(",\"receipts\":");
        write_json_strings(&mut out, patterns);
    }
    if let Some(on) = config.moot {
        out.push_str(&format!(",\"moot\":{on}"));
    }
    if !config.merge.union_tables.is_empty() {
        out.push_str(",\"merge\":{\"union_tables\":{");
        for (i, (file, table)) in config.merge.union_tables.iter().enumerate() {
            if i > 0 { out.push(','); }
            write_json_string(&mut out, file);
            out.push(':');
            write_json_string(&mut out, table);
        }
        out.push_str("}}");
    }
    if let Some(seconds) = config.join_wait_seconds {
        out.push_str(&format!(",\"join_wait_seconds\":{seconds}"));
    }
    if let Some(remote) = &config.checkpoint_remote {
        out.push_str(",\"checkpoint_remote\":");
        write_json_string(&mut out, remote);
    }
    out.push_str("}\n");
    out
}
