//! The integrity check, run in its own thread.

use std::sync::{Arc, Mutex};
use std::thread;

use crate::db::{check_integrity_of, DbError, IntegrityReport};

use super::App;

pub type AsyncIntegrity = Arc<Mutex<Option<Result<IntegrityReport, DbError>>>>;

impl App {
    pub(crate) fn start_integrity_check(&mut self) {
        let Some(path) = self.db.as_ref().map(|db| db.path.clone()) else {
            return;
        };
        let result: AsyncIntegrity = Arc::new(Mutex::new(None));
        let shared = result.clone();
        thread::spawn(move || {
            let report = check_integrity_of(&path);
            *shared.lock().unwrap() = Some(report);
        });
        self.integrity = Some(result);
    }
}
