use wuji_types::{LockName, LockRecord};

pub(super) fn waiting<'a>(
    name: &'a LockName,
    notice: &'a dyn Fn(&LockName, &LockRecord),
) -> impl FnOnce(&LockRecord) + 'a {
    move |holder| notice(name, holder)
}
