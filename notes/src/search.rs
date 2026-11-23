//! Full-text search over the current markdown and title. SQLite maintains the
//! index in the same transaction as the CRDT's materialized text.
use crate::{NotesEvent, NotesStore, StoreError};
use rusqlite::{types::Value, Connection, TransactionBehavior};
use std::sync::Arc;

pub(crate) fn install(conn: &mut Connection) -> rusqlite::Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let installed: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name = 'note_fts')",
        [],
        |r| r.get(0),
    )?;
    if !installed {
        tx.execute_batch("
            CREATE VIRTUAL TABLE note_fts USING fts5(title, text, content='docs', content_rowid='seq');
            INSERT INTO note_fts(rowid,title,text) SELECT seq,title,text FROM docs WHERE deleted_at IS NULL;
            CREATE TRIGGER note_fts_insert AFTER INSERT ON docs WHEN new.deleted_at IS NULL BEGIN
              INSERT INTO note_fts(rowid,title,text) VALUES(new.seq,new.title,new.text);
            END;
            CREATE TRIGGER note_fts_update AFTER UPDATE OF title,text,deleted_at ON docs BEGIN
              INSERT INTO note_fts(note_fts,rowid,title,text) SELECT 'delete',old.seq,old.title,old.text WHERE old.deleted_at IS NULL;
              INSERT INTO note_fts(rowid,title,text) SELECT new.seq,new.title,new.text WHERE new.deleted_at IS NULL;
            END;
            CREATE TRIGGER note_fts_delete AFTER DELETE ON docs WHEN old.deleted_at IS NULL BEGIN
              INSERT INTO note_fts(note_fts,rowid,title,text) VALUES('delete',old.seq,old.title,old.text);
            END;
        ")?;
    }
    tx.commit()
}

impl NotesStore {
    pub(crate) async fn search(
        self: &Arc<Self>,
        query: String,
        orgs: Vec<String>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<NotesEvent>, StoreError> {
        let words: Vec<_> = query
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(|w| format!("\"{w}\"*"))
            .collect();
        if words.is_empty() || orgs.is_empty() {
            return Ok(Vec::new());
        }
        self.blocking(move |s| {
            let conn = s.lock();
            let placeholders = vec!["?"; orgs.len()].join(",");
            let sql = format!(
                "SELECT d.id,d.org,d.title,substr(snippet(note_fts,1,'','','…',20),1,480)
                FROM note_fts JOIN docs d ON d.seq=note_fts.rowid
                WHERE note_fts MATCH ? AND d.deleted_at IS NULL AND d.org IN ({placeholders})
                ORDER BY bm25(note_fts,5,1), d.seq DESC LIMIT ? OFFSET ?"
            );
            let mut params = vec![Value::Text(words.join(" AND "))];
            params.extend(orgs.into_iter().map(Value::Text));
            params.push(i64::from(limit.clamp(1, 100)).into());
            params.push(i64::from(offset).into());
            let mut stmt = conn.prepare(&sql)?;
            let hits = stmt
                .query_map(rusqlite::params_from_iter(params), |r| {
                    Ok(NotesEvent::SearchHit {
                        id: r.get(0)?,
                        org: r.get(1)?,
                        title: r.get(2)?,
                        snippet: r.get(3)?,
                    })
                })?
                .collect::<Result<_, _>>()?;
            Ok(hits)
        })
        .await
    }
}
