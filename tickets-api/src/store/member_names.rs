//! Display names observed for authenticated principals. The grant remains keyed by principal.
use super::Store;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub(super) type Names = BTreeMap<String, BTreeSet<String>>;

pub(super) fn load(conn: &rusqlite::Connection) -> rusqlite::Result<Names> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS member_names (
        principal TEXT NOT NULL, name TEXT NOT NULL, PRIMARY KEY(principal,name))",
    )?;
    let mut names = Names::new();
    // Include history from versions that predate the directory.
    let mut stmt = conn.prepare("SELECT principal,name FROM member_names UNION
        SELECT actor,name FROM revisions WHERE name IS NOT NULL UNION
        SELECT actor,name FROM transitions WHERE name IS NOT NULL UNION
        SELECT by_principal,by_name FROM answers WHERE by_name IS NOT NULL AND by_principal IS NOT NULL")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let name: String = row.get(1)?;
        if displayable(&name) {
            names.entry(row.get(0)?).or_default().insert(name);
        }
    }
    Ok(names)
}

fn displayable(name: &str) -> bool {
    let s = name.trim();
    !s.is_empty()
        && s.len() <= 128
        && !s.chars().any(char::is_control)
        && !s
            .as_bytes()
            .windows(64)
            .any(|w| w.iter().all(u8::is_ascii_hexdigit))
        && !s.contains("PRIVATE KEY")
}

impl Store {
    pub(crate) fn member_names(&self, principal: &str) -> Vec<String> {
        self.tickets
            .read()
            .expect("store lock poisoned")
            .member_names
            .get(principal)
            .into_iter()
            .flatten()
            .cloned()
            .collect()
    }

    pub(crate) fn observe_member_name(self: &Arc<Self>, principal: &str, name: &str) {
        let name = name.trim();
        if !displayable(name)
            || self
                .tickets
                .read()
                .expect("store lock poisoned")
                .member_names
                .get(principal)
                .is_some_and(|s| s.contains(name) || s.len() >= 32)
        {
            return;
        }
        let (store, principal, name) = (self.clone(), principal.to_owned(), name.to_owned());
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(async move {
                let serial = store.serial().await;
                if store
                    .tickets
                    .read()
                    .expect("store lock poisoned")
                    .member_names
                    .get(&principal)
                    .is_some_and(|s| s.contains(&name) || s.len() >= 32)
                {
                    return;
                }
                let saved = store
                    .write(
                        serial,
                        move |tx| {
                            tx.execute(
                                "INSERT OR IGNORE INTO member_names VALUES (?1, ?2)",
                                (&principal, &name),
                            )?;
                            Ok((principal, name))
                        },
                        |cache, (p, n)| {
                            cache
                                .member_names
                                .entry(p.clone())
                                .or_default()
                                .insert(n.clone());
                        },
                        |_, (), _| (),
                    )
                    .await;
                if let Err(e) = saved {
                    tracing::warn!("could not keep member display name: {e}");
                }
            });
        }
    }
}
