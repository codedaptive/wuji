//! A zone, request and attempts in one disposable repository.
use super::attempt_support::Attempts;
use crate::{support::setup, FOLDERS_WAIT};
use std::path::PathBuf;

pub struct Every { pub a: Attempts, pub zone: PathBuf }
impl Every {
    pub fn new(n: u32) -> Self {
        let a = Attempts::with(n);
        let zone = a.request.parent().unwrap().join("zone");
        folders::make_zone_folder_waiting(&setup(&a.f.git, &zone), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
        Self { a, zone }
    }
    pub fn paths(&self) -> Vec<PathBuf> {
        vec![self.a.folder(1), self.a.folder(2), self.a.request.clone(), self.zone.clone()]
    }
}

