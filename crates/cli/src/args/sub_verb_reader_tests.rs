// codechi:test zit
use super::sub_verb_reader;
use verbs::args::VERBS;

fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|word| word.to_string()).collect()
}

#[test]
fn evidence_folder_guard_and_zone_read_their_sub_verb_and_no_other_verb_has_a_reader() {
    for (verb, line) in [
        ("evidence", &["list", "HEAD"][..]),
        ("guard", &["install"][..]),
        ("folder", &["request", "core"][..]),
        ("zone", &["set", "core=src"][..]),
    ] {
        let read = sub_verb_reader(verb).unwrap_or_else(|| panic!("{verb} takes a sub-verb"));
        assert_eq!(read(&words(line)), None, "{verb} {line:?}");
    }
    for verb in VERBS.iter().map(|spec| spec.name).filter(|name| !["evidence", "folder", "guard", "zone"].contains(name))
    {
        assert!(sub_verb_reader(verb).is_none(), "{verb}");
    }
}
