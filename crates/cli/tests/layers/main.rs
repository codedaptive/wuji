// codechi:test zit
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

fn assign_kinds<'k>(kinds: &'k str, names: &BTreeSet<&str>, errors: &mut Vec<String>) -> BTreeMap<&'k str, &'k str> {
    let mut assigned = BTreeMap::new();
    for line in kinds.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (name, kind) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let kind = kind.trim();
        if !names.contains(name) {
            errors.push(format!("kind names no package: {name}"));
        }
        if !matches!(kind, "data" | "pure" | "interface" | "logic" | "implementation" | "program") {
            errors.push(format!("unknown kind: {line}"));
        }
        if assigned.contains_key(name) {
            errors.push(format!("package on more than one kinds line: {name}"));
        }
        assigned.entry(name).or_insert(kind);
    }
    for name in names {
        if !assigned.contains_key(name) {
            errors.push(format!("missing kind: {name}"));
        }
    }
    assigned
}

fn check(kinds: &str, allowlist: &str, packages: &[(String, Vec<String>)]) -> Vec<String> {
    let names: BTreeSet<&str> = packages.iter().map(|(name, _)| name.as_str()).collect();
    let mut errors = Vec::new();
    let assigned = assign_kinds(kinds, &names, &mut errors);
    let mut allowed = BTreeSet::new();
    let mut previous: Option<&str> = None;
    for line in allowlist.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if previous.is_some_and(|previous| previous >= line) {
            errors.push(format!("allowlist is not sorted: {line}"));
        }
        previous = Some(line);
        let (from, to) = line.split_once(" -> ").unwrap_or((line, ""));
        allowed.insert((from, to));
    }
    let permitted = |from: &str, to: &str| match from {
        "data" => false,
        "pure" => matches!(to, "data" | "pure"),
        "interface" => to == "data",
        "logic" | "implementation" => matches!(to, "data" | "pure" | "interface"),
        "program" => true,
        _ => false,
    };
    let edges: BTreeSet<(&str, &str)> = packages.iter().flat_map(|(from, deps)| {
        deps.iter().filter(|to| names.contains(to.as_str())).map(move |to| (from.as_str(), to.as_str()))
    }).collect();
    for &(from, to) in &edges {
        if let (Some(&from_kind), Some(&to_kind)) = (assigned.get(from), assigned.get(to)) {
            if !permitted(from_kind, to_kind) && !allowed.contains(&(from, to)) {
                errors.push(format!("forbidden dependency: {from} -> {to}"));
            }
        }
    }
    for &(from, to) in &allowed {
        if !edges.contains(&(from, to)) {
            errors.push(format!("allowlist is not a dependency: {from} -> {to}"));
        } else if let (Some(&from_kind), Some(&to_kind)) = (assigned.get(from), assigned.get(to)) {
            if permitted(from_kind, to_kind) {
                errors.push(format!("allowlist is now allowed: {from} -> {to}"));
            }
        }
    }
    errors
}

type BreachCase<'a> = (&'a str, &'a str, &'a str, &'a [(&'a str, &'a [&'a str])], &'a [&'a str]);

#[test]
fn check_names_each_breach() {
    let cases: &[BreachCase] = &[
        ("clean", "a logic\nb data\n", "", &[("a", &["b"]), ("b", &[])], &[]),
        ("missing_kind", "a logic\n", "", &[("a", &[]), ("b", &[])], &["missing kind: b"]),
        ("kind_names_no_package", "a logic\nextra data\n", "", &[("a", &[])], &["kind names no package: extra"]),
        ("unknown_kind", "a mystery\n", "", &[("a", &[])], &["unknown kind: a mystery"]),
        ("forbidden_not_allowed", "a logic\nb implementation\n", "", &[("a", &["b"]), ("b", &[])], &["forbidden dependency: a -> b"]),
        ("allowlist_not_a_dependency", "a logic\nb implementation\n", "a -> b\n", &[("a", &[]), ("b", &[])], &["allowlist is not a dependency: a -> b"]),
        ("allowlist_now_allowed", "a logic\nb data\n", "a -> b\n", &[("a", &["b"]), ("b", &[])], &["allowlist is now allowed: a -> b"]),
        ("kind_named_twice", "a logic\na data\n", "", &[("a", &[])], &["package on more than one kinds line: a"]),
        ("allowlist_unsorted", "a logic\nb implementation\nc implementation\n", "a -> b\na -> c\na -> b\n", &[("a", &["b", "c"]), ("b", &[]), ("c", &[])], &["allowlist is not sorted: a -> b"]),
    ];
    let mut failures = Vec::new();
    for (row, kinds, allowlist, packages, expected) in cases {
        let packages: Vec<_> = packages.iter().map(|(name, deps)| {
            (name.to_string(), deps.iter().map(|dep| dep.to_string()).collect())
        }).collect();
        let actual = check(kinds, allowlist, &packages);
        if actual != *expected {
            failures.push(format!("{row}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn workspace_keeps_the_table() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(["metadata", "--format-version", "1", "--no-deps", "--offline", "--locked"])
        .current_dir(root)
        .output()
        .expect("run cargo metadata");
    assert!(output.status.success(), "cargo metadata: {}", String::from_utf8_lossy(&output.stderr));
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).expect("parse cargo metadata");
    let members = metadata["workspace_members"].as_array().expect("workspace members");
    let workspace: Vec<_> = metadata["packages"].as_array().expect("packages").iter()
        .filter(|package| members.contains(&package["id"]))
        .collect();
    let names: BTreeSet<_> = workspace.iter().map(|package| package["name"].as_str().expect("package name")).collect();
    let packages: Vec<_> = workspace.iter().map(|package| {
        let name = package["name"].as_str().expect("package name").to_string();
        let deps = package["dependencies"].as_array().expect("dependencies").iter()
            .filter(|dep| dep["kind"].is_null())
            .map(|dep| dep["name"].as_str().expect("dependency name"))
            .filter(|name| names.contains(name))
            .map(str::to_string)
            .collect();
        (name, deps)
    }).collect();
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/layers");
    let kinds = std::fs::read_to_string(directory.join("kinds.txt")).expect("read kinds.txt");
    let allowlist = std::fs::read_to_string(directory.join("allowlist.txt")).expect("read allowlist.txt");
    let errors = check(&kinds, &allowlist, &packages);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
