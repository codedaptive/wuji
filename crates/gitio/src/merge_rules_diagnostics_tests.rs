// codechi:test zut
use crate::MergeRules;

#[test]
fn diagnostics_preserves_lines_after_poisoning() {
    let rules = MergeRules::default();
    rules.diagnostics.lock().unwrap().insert("x: before".into());
    let worker = rules.clone();
    let thread = std::thread::spawn(move || {
        let _guard = worker.diagnostics.lock().unwrap();
        panic!();
    });
    assert!(thread.join().is_err());
    assert_eq!(rules.diagnostics(), vec!["x: before".to_string()]);
    assert!(rules.diagnostics.is_poisoned());
}
