//! Sentences with values: plurals, numbers and named parameters.

use super::T;

impl T {
    pub fn page_summary(&self, page: usize, pages: usize, rows: i64) -> String {
        fill(
            self.page_summary,
            &[
                ("page", &page.to_string()),
                ("pages", &pages.to_string()),
                ("rows", &self.rows(rows)),
            ],
        )
    }

    pub fn imported_summary(&self, rows: usize) -> String {
        let template = if rows == 1 {
            self.imported_one
        } else {
            self.imported_other
        };
        fill(template, &[("count", &rows.to_string())])
    }

    pub fn stats_title(&self, table: &str, rows: i64) -> String {
        fill(
            self.stats_title,
            &[("table", table), ("rows", &self.rows(rows))],
        )
    }

    /// A number computed by the application, with the decimal mark of the language.
    pub fn decimal(&self, value: f64, decimals: usize) -> String {
        format!("{value:.decimals$}").replace('.', &self.decimal_mark.to_string())
    }

    /// In `pt-PT` and in English only 1 is singular; 0 takes the plural.
    fn rows(&self, count: i64) -> String {
        let template = if count == 1 {
            self.rows_one
        } else {
            self.rows_other
        };
        fill(template, &[("count", &count.to_string())])
    }
}

/// Replaces each `{name}` of the template in a single pass, so that braces inside a
/// value are kept as they are.
pub fn fill(template: &str, params: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let found = params.iter().find_map(|(name, value)| {
            let after = rest[1..].strip_prefix(name)?.strip_prefix('}')?;
            Some((*value, after))
        });
        match found {
            Some((value, after)) => {
                out.push_str(value);
                rest = after;
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}
