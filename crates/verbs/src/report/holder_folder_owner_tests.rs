// codechi:test zut
use super::Holder;

#[test]
fn folder_owner_names_the_holder() {
    let rows = [
        (Holder::Request, "this request's folder"),
        (Holder::Checkout, "this checkout's folder"),
    ];
    for (holder, words) in rows {
        assert_eq!(holder.folder_owner(), words, "{holder:?}");
    }
}
