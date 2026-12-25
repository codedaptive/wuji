// codechi:test zut
use crate::MergeRules;

#[test]
fn note_appends_to_shared_diagnostics_after_poisoning() {
    let rules = MergeRules::default();
    rules.note("x: before".into());
    let shared = rules.clone();
    let worker = rules.clone();
    let thread = std::thread::spawn(move || {
        let _guard = worker.diagnostics.lock().unwrap();
        panic!();
    });
    assert!(thread.join().is_err());
    assert!(rules.diagnostics.is_poisoned());
    rules.note("y: after".into());
    let expected = vec!["x: before".to_string(), "y: after".to_string()];
    assert_eq!(rules.diagnostics(), expected);
    assert_eq!(shared.diagnostics(), expected);
}
