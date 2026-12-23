use super::takeover_guard::TakeoverGuard;

impl Drop for TakeoverGuard<'_> {
    fn drop(&mut self) {
        let _ = self.0.remove(self.1);
    }
}
