use crate::store::{Node, Result, Scope};
use crate::{Document, Entry, StudyEvent, StudyStore};
use rusqlite::{OptionalExtension, Row, Transaction};

fn entry(r: &Row<'_>) -> rusqlite::Result<Entry> {
    Ok(Entry {
        id: r.get(0)?,
        kind: r.get(1)?,
        title: r.get(2)?,
        parent: r.get(3)?,
        depth: r.get(4)?,
    })
}

/// A fixed-width position per edge sorts a prefix before its descendants,
/// and siblings numerically even once a parent holds ten or more.
fn outline(tx: &Transaction<'_>, id: &str) -> Result<Vec<Entry>> {
    let mut stmt = tx.prepare(
        "WITH RECURSIVE tree(id,depth,ordering) AS (
        SELECT ?1,0,'' UNION ALL
        SELECT d.id,t.depth+1,t.ordering || '/' || printf('%020d',d.position)
        FROM documents d JOIN tree t ON t.id = d.parent)
        SELECT d.id,d.kind,d.title,d.parent,t.depth FROM tree t JOIN documents d ON t.id = d.id ORDER BY t.ordering",
    )?;
    let rows = stmt.query_map([id], entry)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

impl StudyStore {
    pub(crate) fn outline(&self, scope: &impl Scope, id: Option<&str>, orgs: &[String]) -> Result<StudyEvent> {
        self.transaction(|tx| {
            let mut items = Vec::new();
            if let Some(id) = id {
                scope.permit(&Node::reached(tx, scope, id)?.org)?;
                items = outline(tx, id)?;
            } else {
                let mut stmt =
                    tx.prepare("SELECT id,kind,title,parent,0 FROM documents WHERE org = ?1 AND parent IS NULL ORDER BY position")?;
                for org in orgs {
                    if scope.holds(scope.grant(), org)? && scope.holds("study.get", org)? {
                        for item in stmt.query_map([org], entry)? {
                            items.push(item?);
                        }
                    }
                }
            }
            Ok(StudyEvent::Outline { items })
        })
    }

    pub(crate) fn get(&self, scope: &impl Scope, id: &str) -> Result<StudyEvent> {
        self.transaction(|tx| {
            let node = Node::reached(tx, scope, id)?;
            let (title, body) = tx.query_row("SELECT title, body FROM documents WHERE id = ?1", [id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?;
            let mut stmt = tx.prepare("SELECT id FROM documents WHERE parent = ?1 ORDER BY position")?;
            let children = stmt.query_map([id], |r| r.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;

            // After the last child, continue at the first ancestor with a following sibling.
            let mut next = children.first().cloned();
            let mut path = vec![id.to_string()];
            let mut parent = node.parent.clone();
            while let Some(p) = parent {
                if next.is_none() {
                    next = tx
                        .query_row(
                            "SELECT id FROM documents WHERE parent = ?1 AND position >
                        (SELECT position FROM documents WHERE id = ?2) ORDER BY position LIMIT 1",
                            [&p, path.last().unwrap()],
                            |r| r.get(0),
                        )
                        .optional()?;
                }
                parent = tx.query_row("SELECT parent FROM documents WHERE id = ?1", [&p], |r| r.get(0))?;
                path.push(p);
            }
            path.reverse();

            // The previous document is the preceding sibling's last descendant, or the parent.
            let mut previous: Option<String> = tx
                .query_row(
                    "SELECT id FROM documents WHERE parent = ?1 AND position <
                (SELECT position FROM documents WHERE id = ?2) ORDER BY position DESC LIMIT 1",
                    rusqlite::params![node.parent, id],
                    |r| r.get(0),
                )
                .optional()?;
            if previous.is_some() {
                while let Some(last) = tx
                    .query_row(
                        "SELECT id FROM documents WHERE parent = ?1 ORDER BY position DESC LIMIT 1",
                        [&previous],
                        |r| r.get::<_, String>(0),
                    )
                    .optional()?
                {
                    previous = Some(last);
                }
            } else {
                previous.clone_from(&node.parent);
            }
            let document = Document {
                id: id.into(),
                kind: node.kind,
                org: node.org,
                title,
                body,
                parent: node.parent,
            };
            Ok(StudyEvent::Document {
                document,
                path,
                children,
                previous,
                next,
            })
        })
    }
}
