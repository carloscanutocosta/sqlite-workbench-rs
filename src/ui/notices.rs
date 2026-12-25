//! Puts the notices of the application on screen, in the current language.

use super::Gui;
use crate::app::Notice;
use crate::i18n::{self, fill, T};

use super::error_text::db_error;

/// How long a message stays in the footer.
const SECONDS: f64 = 3.0;

fn sentence(t: &T, notice: &Notice) -> String {
    let detail = |text: &str| fill(t.error_with_detail, &[("detail", text)]);
    match notice {
        Notice::Success => t.success.into(),
        Notice::DatabaseEmpty => t.db_empty_warning.into(),
        Notice::LoadDatabaseFirst => t.load_db_first.into(),
        Notice::Vacuumed => t.vacuum_success.into(),
        Notice::NoDataToExport => t.no_data_export.into(),
        Notice::Exported => t.export_success.into(),
        Notice::ExportFailed(error) => fill(t.export_error, &[("detail", error)]),
        Notice::StatsSaved(path) => fill(t.stats_saved, &[("path", path)]),
        Notice::Imported(rows) => t.imported_summary(*rows),
        Notice::RecordUpdated => t.record_updated.into(),
        Notice::RecordInserted => t.record_inserted.into(),
        Notice::Failed(error) => detail(error),
        Notice::Database(error) => detail(&db_error(t, error)),
    }
}

impl Gui {
    pub(crate) fn t(&self) -> &'static T {
        i18n::get(&self.app.settings.language)
    }

    /// Takes the pending notices; the footer has room for the last one.
    pub(crate) fn show_notices(&mut self) {
        if let Some(notice) = std::mem::take(&mut self.app.notices).pop() {
            self.toast = Some((sentence(self.t(), &notice), SECONDS));
        }
    }
}
