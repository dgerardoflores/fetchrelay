use rusqlite::{Connection, params};
use fetchrelay_core::domain::collection::{Collection, CollectionSource};

use crate::error::{DbError, atomically};
use crate::groups;
use crate::rows::decode;

pub(crate) fn all(conn: &Connection) -> Result<Vec<Collection>, DbError> {
    let mut stmt = conn
        .prepare("SELECT id, name, created_at, source, variables FROM collections ORDER BY created_at ASC")?;
    let rows = stmt.query_map([], |r| {
        let id: String = r.get(0)?;
        let source: Option<String> = r.get(3)?;
        Ok(Collection {
            variables: r.get::<_, Option<String>>(4)?.and_then(|json| decode(&json, "variables of collection", &id)).unwrap_or_default(),
            source: source.and_then(|json| decode(&json, "source of collection", &id)),
            id,
            name: r.get(1)?,
            created_at: r.get(2)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub(crate) fn insert(conn: &Connection, c: &Collection) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO collections (id, name, created_at, source, variables) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![c.id, c.name, c.created_at, source_json(c.source.as_ref())?, serde_json::to_string(&c.variables)?],
    )?;
    Ok(())
}

/// Inserts `c`, or renames the collection with its id and sets its source.
pub(crate) fn upsert(conn: &Connection, c: &Collection) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO collections (id, name, created_at, source, variables) VALUES (?1, ?2, ?3, ?4, ?5) \
         ON CONFLICT(id) DO UPDATE SET name = excluded.name, source = excluded.source, variables = excluded.variables",
        params![c.id, c.name, c.created_at, source_json(c.source.as_ref())?, serde_json::to_string(&c.variables)?],
    )?;
    Ok(())
}

fn source_json(source: Option<&CollectionSource>) -> Result<Option<String>, DbError> {
    Ok(source.map(serde_json::to_string).transpose()?)
}

pub(crate) fn rename(conn: &Connection, id: &str, name: &str) -> Result<(), DbError> {
    conn.execute(
        "UPDATE collections SET name=?1 WHERE id=?2",
        params![name, id],
    )?;
    Ok(())
}

/// Deletes the collection with every request and group inside it.
pub(crate) fn delete(conn: &Connection, id: &str) -> Result<(), DbError> {
    atomically(conn, || {
        conn.execute("DELETE FROM requests WHERE collection_id=?1", params![id])?;
        let groups = groups::all(conn)?;
        let mut delete_group = conn.prepare_cached("DELETE FROM groups WHERE id=?1")?;
        for group in groups::descendants(&groups, id, true) {
            delete_group.execute(params![group])?;
        }
        conn.execute("DELETE FROM collections WHERE id=?1", params![id])?;
        Ok(())
    })
}
