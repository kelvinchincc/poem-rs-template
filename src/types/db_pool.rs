// __LICENSE__

#[derive(Debug, Clone)]
pub enum DbPool {
    Sqlite(sqlx::sqlite::SqlitePool),
}
