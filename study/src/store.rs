use crate::{Kind, StudyEvent, StudyTitle};
use menger_notes::vocab::{draw, id_of_bits};
use menger_notes::NoteBody;
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use std::{path::Path, sync::Mutex};

pub struct StudyStore(Mutex<Connection>);

#[derive(Debug)]
pub(crate) enum Failure {
    NotFound,
    Refused(&'static str, String),
    Service(String),
}

impl From<rusqlite::Error> for Failure {
    fn from(error: rusqlite::Error) -> Self {
        Self::Service(error.to_string())
    }
}

impl From<Failure> for StudyEvent {
    fn from(error: Failure) -> Self {
        match error {
            Failure::NotFound => Self::NotFound,
            Failure::Refused(reason, message) => Self::Refused {
                reason: reason.into(),
                message,
            },
            Failure::Service(message) => Self::Error { message },
        }
    }
}

pub(crate) type Result<T> = std::result::Result<T, Failure>;

pub(crate) trait Scope {
    fn holds(&self, grant: &str, org: &str) -> Result<bool>;
    fn grant(&self) -> &'static str;

    fn permit(&self, org: &str) -> Result<()> {
        if self.holds(self.grant(), org)? {
            Ok(())
        } else {
            Err(Failure::Refused("forbidden", format!("{} is required on {org}:", self.grant())))
        }
    }
}

pub(crate) struct Node {
    pub org: String,
    pub kind: Kind,
    pub parent: Option<String>,
    position: i64,
}

impl Node {
    pub fn reached(tx: &Transaction<'_>, scope: &impl Scope, id: &str) -> Result<Self> {
        let node = tx
            .query_row("SELECT org, kind, parent, position FROM documents WHERE id = ?1", [id], |r| {
                Ok(Self {
                    org: r.get(0)?,
                    kind: r.get(1)?,
                    parent: r.get(2)?,
                    position: r.get(3)?,
                })
            })
            .optional()?
            .ok_or(Failure::NotFound)?;
        if !scope.holds("study.get", &node.org)? {
            return Err(Failure::NotFound);
        }
        Ok(node)
    }
}

pub(crate) struct New<'a> {
    pub kind: Kind,
    pub title: &'a StudyTitle,
    pub body: Option<&'a NoteBody>,
    pub org: Option<&'a str>,
    pub parent: Option<&'a str>,
    pub after: Option<&'a str>,
}

fn placement(kind: Kind, parent: Option<&Node>, org: Option<&str>) -> Result<()> {
    match parent {
        Some(p) if p.kind < kind && org.is_none_or(|org| org == p.org) => Ok(()),
        None if kind == Kind::Course => Ok(()),
        _ => Err(Failure::Refused(
            "misplaced",
            format!(
                "cannot place {} under {}: only a course may be a root, and a parent must have an earlier kind in the same organization",
                kind.name(),
                parent.map_or("no parent", |p| p.kind.name())
            ),
        )),
    }
}

enum Position<'a> {
    First,
    Last,
    After(&'a str),
}

/// Make room at the destination inside the same transaction as the write.
/// Gaps left by a move or delete do not change the order of surviving siblings.
fn position(tx: &Transaction<'_>, scope: &impl Scope, org: &str, parent: Option<&str>, place: Position<'_>) -> Result<i64> {
    let index = match place {
        Position::First => 0,
        Position::Last => {
            return Ok(tx.query_row(
                "SELECT coalesce(max(position), -1) + 1 FROM documents WHERE org = ?1 AND parent IS ?2",
                params![org, parent],
                |r| r.get(0),
            )?)
        }
        Position::After(id) => {
            let sibling = Node::reached(tx, scope, id)?;
            if sibling.org != org || sibling.parent.as_deref() != parent {
                return Err(Failure::Refused("not_sibling", format!("{id} is not a sibling at the destination")));
            }
            sibling.position + 1
        }
    };
    tx.execute(
        "UPDATE documents SET position = position + 1 WHERE org = ?1 AND parent IS ?2 AND position >= ?3",
        params![org, parent, index],
    )?;
    Ok(index)
}

impl StudyStore {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let db = Connection::open(path)?;
        db.execute_batch(
            "PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;
            CREATE TABLE IF NOT EXISTS issued (id TEXT PRIMARY KEY);
            CREATE TABLE IF NOT EXISTS documents (
                id TEXT PRIMARY KEY REFERENCES issued(id), org TEXT NOT NULL,
                kind TEXT NOT NULL CHECK(kind IN ('course','unit','lesson','concept')),
                title TEXT NOT NULL, body TEXT NOT NULL,
                parent TEXT REFERENCES documents(id) ON DELETE CASCADE, position INTEGER NOT NULL);
            CREATE INDEX IF NOT EXISTS siblings ON documents(org, parent, position);
            CREATE INDEX IF NOT EXISTS children ON documents(parent, position);",
        )?;
        Ok(Self(Mutex::new(db)))
    }

    pub(crate) fn transaction<T>(&self, f: impl FnOnce(&Transaction<'_>) -> Result<T>) -> Result<T> {
        let mut conn = self.0.lock().unwrap_or_else(|p| p.into_inner());
        let tx = conn.transaction()?;
        let answer = f(&tx)?;
        tx.commit()?;
        Ok(answer)
    }

    pub(crate) fn create(&self, scope: &impl Scope, doc: New<'_>, orgs: &[String]) -> Result<StudyEvent> {
        self.transaction(|tx| {
            let parent = doc.parent.map(|id| Node::reached(tx, scope, id)).transpose()?;
            placement(doc.kind, parent.as_ref(), doc.org)?;
            let org = match (&parent, doc.org) {
                (Some(p), _) => &p.org,
                (None, Some(org)) => orgs.iter().find(|o| *o == org).ok_or(Failure::NotFound)?,
                (None, None) => {
                    let mut writable = None;
                    for org in orgs {
                        if scope.holds(scope.grant(), org)? {
                            writable = Some(org);
                            break;
                        }
                    }
                    writable.ok_or_else(|| Failure::Refused("forbidden", "no organization permits study.create".into()))?
                }
            };
            scope.permit(org)?;
            let pos = position(tx, scope, org, doc.parent, doc.after.map_or(Position::Last, Position::After))?;
            let id = loop {
                let id = id_of_bits(draw());
                if tx.execute("INSERT INTO issued VALUES (?1) ON CONFLICT DO NOTHING", [&id])? == 1 {
                    break id;
                }
            };
            tx.execute(
                "INSERT INTO documents (id, org, kind, title, body, parent, position) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![
                    id,
                    org,
                    doc.kind.name(),
                    doc.title.as_str(),
                    doc.body.map_or_else(|| doc.kind.shape(), NoteBody::as_str),
                    doc.parent,
                    pos
                ],
            )?;
            Ok(StudyEvent::Created { id })
        })
    }

    pub(crate) fn amend(&self, scope: &impl Scope, id: &str, title: Option<&StudyTitle>, body: Option<&NoteBody>) -> Result<StudyEvent> {
        self.transaction(|tx| {
            scope.permit(&Node::reached(tx, scope, id)?.org)?;
            if title.is_none() && body.is_none() {
                return Err(Failure::Refused("empty_amendment", "supply a title or body to amend".into()));
            }
            tx.execute(
                "UPDATE documents SET title = coalesce(?2,title), body = coalesce(?3,body) WHERE id = ?1",
                params![id, title.map(StudyTitle::as_str), body.map(NoteBody::as_str)],
            )?;
            Ok(StudyEvent::Amended { id: id.into() })
        })
    }

    pub(crate) fn relocate(&self, scope: &impl Scope, id: &str, parent: Option<&str>, after: Option<&str>) -> Result<StudyEvent> {
        self.transaction(|tx| {
            let node = Node::reached(tx, scope, id)?;
            scope.permit(&node.org)?;
            let parent = parent.or(node.parent.as_deref());
            let destination = parent.map(|p| Node::reached(tx, scope, p)).transpose()?;
            // Every descendant has a strictly later kind, so this check also excludes every cycle.
            placement(node.kind, destination.as_ref(), Some(&node.org))?;
            if after == Some(id) {
                return Err(Failure::Refused("not_sibling", "a document cannot follow itself".into()));
            }
            let pos = position(tx, scope, &node.org, parent, after.map_or(Position::First, Position::After))?;
            tx.execute(
                "UPDATE documents SET parent = ?2, position = ?3 WHERE id = ?1",
                params![id, parent, pos],
            )?;
            Ok(StudyEvent::Moved { id: id.into() })
        })
    }

    pub(crate) fn delete(&self, scope: &impl Scope, id: &str, subtree: bool) -> Result<StudyEvent> {
        self.transaction(|tx| {
            scope.permit(&Node::reached(tx, scope, id)?.org)?;
            let count: usize = tx.query_row(
                "WITH RECURSIVE tree(id) AS (SELECT ?1 UNION ALL
                SELECT d.id FROM documents d JOIN tree ON d.parent = tree.id) SELECT count(*) FROM tree",
                [id],
                |r| r.get(0),
            )?;
            if !subtree && count > 1 {
                return Err(Failure::Refused(
                    "has_children",
                    format!("this document holds {} descendants; pass subtree to delete them with it", count - 1),
                ));
            }
            tx.execute("DELETE FROM documents WHERE id = ?1", [id])?;
            Ok(StudyEvent::Deleted { id: id.into(), count })
        })
    }
}

#[cfg(test)]
mod tests;
