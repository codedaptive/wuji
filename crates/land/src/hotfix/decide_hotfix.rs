use crate::hotfix::HotfixStep;
use std::slice::from_ref;
use wuji_types::Oid;

pub(crate) fn decide_hotfix(origin: &Oid, hotfix: &Oid, parents: &[Oid]) -> HotfixStep {
    if origin == hotfix {
        return HotfixStep::Repeat;
    }
    if parents != from_ref(origin) {
        return HotfixStep::NotOnOrigin;
    }
    HotfixStep::Publish
}
