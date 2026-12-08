use crate::{CoreError, Result};
use rusqlite::{Connection, TransactionBehavior};

pub(crate) const SCHEMA_VERSION: i64 = 1;
const SCHEMA: &str = include_str!("../migrations/001.sql");

pub(crate) fn migrate(conn: &mut Connection) -> Result<()> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version > SCHEMA_VERSION {
        return Err(CoreError::NewerSchema);
    }
    if version == 0 {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let locked_version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if locked_version == 0 {
            tx.execute_batch(SCHEMA)?;
            tx.execute_batch("PRAGMA user_version=1;")?;
        } else if locked_version > SCHEMA_VERSION {
            return Err(CoreError::NewerSchema);
        }
        tx.commit()?;
    }
    Ok(())
}
