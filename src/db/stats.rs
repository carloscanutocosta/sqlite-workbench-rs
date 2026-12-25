//! Statistics of a column.

use super::error::engine;
use super::{ColumnStats, DatabaseManager, DbError};

impl DatabaseManager {
    pub fn get_column_stats(&self, table: &str, col: &str) -> Result<ColumnStats, DbError> {
        let safe_table = Self::escape(table);
        let safe_col = Self::escape(col);

        let agg_query = format!(
            "SELECT COUNT(*), COUNT({safe_col}), COUNT(*) - COUNT({safe_col}), \
             COUNT(DISTINCT {safe_col}), MIN({safe_col}), MAX({safe_col}), \
             AVG(CASE WHEN typeof({safe_col}) IN ('integer','real') THEN {safe_col} ELSE NULL END) \
             FROM {safe_table}"
        );

        let mut stats = ColumnStats::default();
        self.conn
            .query_row(&agg_query, [], |row| {
                stats.total_rows = row.get::<_, i64>(0).unwrap_or(0);
                stats.non_null_count = row.get::<_, i64>(1).unwrap_or(0);
                stats.null_count = row.get::<_, i64>(2).unwrap_or(0);
                stats.unique_count = row.get::<_, i64>(3).unwrap_or(0);
                stats.min_value = row.get::<_, Option<String>>(4).unwrap_or(None);
                stats.max_value = row.get::<_, Option<String>>(5).unwrap_or(None);
                stats.avg_value = row.get::<_, Option<f64>>(6).unwrap_or(None);
                Ok(())
            })
            .map_err(engine)?;

        let top_query = format!(
            "SELECT {safe_col}, COUNT(*) as freq FROM {safe_table} \
             WHERE {safe_col} IS NOT NULL GROUP BY {safe_col} ORDER BY freq DESC LIMIT 10"
        );
        let mut stmt = self.conn.prepare(&top_query).map_err(engine)?;
        stats.top_values = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0).unwrap_or_default(),
                    row.get::<_, i64>(1).unwrap_or(0),
                ))
            })
            .map_err(engine)?
            .filter_map(|r| r.ok())
            .collect();

        Ok(stats)
    }
}
