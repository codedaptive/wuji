// codechi:test zut
use super::{ChangeId, ChangeIdError};

#[test]
fn accepts_32_letters_k_to_z_keeping_text() {
    let valid = "kzlymxnwovpuqtrssrtqupvowxnymlzk";
    assert_eq!(ChangeId::parse(valid).unwrap().as_str(), valid);
    for (text, why) in [
        ("", "0 chars"), ("kzlymxnwovpuqtrssrtqupvowxnymlz", "31 chars"),
        ("kzlymxnwovpuqtrssrtqupvowxnymlzkk", "33 chars"),
        ("kzlymxnwovpuqtrssrtqupvowxnyml0k", "'0'"), ("Kzlymxnwovpuqtrssrtqupvowxnymlzk", "'K'"),
        ("jzlymxnwovpuqtrssrtqupvowxnymlzk", "'j'"), ("kzlymxnwovpuqtrssrtqupvowxnymlz{", "'{'") ,
        ("kzlymxnwovpuqtrssrtqupvowxnymlzé", "'é'"),
    ] {
        assert!(matches!(ChangeId::parse(text), Err(ChangeIdError::Malformed { text: bad, reason })
            if bad == text && reason.contains(why) && reason.contains("32 letters k..z")), "{text:?}");
    }
}
