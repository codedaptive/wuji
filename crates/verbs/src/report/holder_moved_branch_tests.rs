// codechi:test zut
use super::Holder;

#[test]
fn moved_branch_names_the_holder() {
    let rows = [
        (Holder::Request, "the request branch"),
        (Holder::Checkout, "the checkout's branch"),
    ];
    for (holder, words) in rows {
        assert_eq!(holder.moved_branch(), words, "{holder:?}");
    }
}
