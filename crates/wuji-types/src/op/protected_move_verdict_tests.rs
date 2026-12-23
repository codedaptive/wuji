// codechi:test zut
use crate::{Oid, OplogError, ProtectedRef, RefMove};

#[test]
fn protected_move_verdict() {
    let a = Oid::parse(&"a".repeat(40)).unwrap();
    let b = Oid::parse(&"b".repeat(40)).unwrap();
    let zero = Oid::parse(&"0".repeat(40)).unwrap();
    let guard = ProtectedRef { refname: "refs/heads/main".into(), by: "origin".into() };
    for (name, new, current, base, expected) in [
        ("delete", &zero, Some(&a), None, Err((Some(&a), &zero))),
        ("delete absent", &zero, None, None, Err((None, &zero))),
        ("create", &b, None, None, Ok(())),
        ("unchanged", &b, Some(&b), None, Ok(())),
        ("fast-forward", &b, Some(&a), Some(&a), Ok(())),
        ("backward", &a, Some(&b), Some(&a), Err((Some(&b), &a))),
        ("no base", &b, Some(&a), None, Err((Some(&a), &b))),
    ] {
        let movement = RefMove { refname: guard.refname.clone(), old: None, new: new.clone() };
        let result = super::protected_move_verdict(&movement, &guard, current, base);
        let got = match &result {
            Ok(()) => Ok(()),
            Err(OplogError::Protected { refname, current, new, by }) => {
                assert_eq!(refname, "refs/heads/main", "{name}");
                assert_eq!(by, "origin", "{name}");
                Err((current.as_ref(), new))
            }
            Err(error) => panic!("{name}: {error:?}"),
        };
        assert_eq!(got, expected, "{name}");
    }
}
