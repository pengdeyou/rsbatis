#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    MigrateStatus,
    MigrateUp { to: Option<i64>, dry_run: bool },
    MigrateDown { to: Option<i64> },
    MigrateNew { name: String },
    New { name: String },
    Help,
    Version,
}
