//! ACCESS-69: how each member signs in — the username, email, login provider
//! and sign-in method their own verified sign-in carried. One row a
//! principal, and the latest sign-in's word: a later sign-in replaces what it
//! carries, and an earlier one still in use (another browser, a session
//! minted from it, which carries no email and no time) only fills what is
//! missing. So two sessions of one person never write over each other in
//! turn. A key signs in as itself: nothing is kept for one.
use super::Store;
pub(crate) use crate::members::MemberIdentity as Identity;
use std::collections::BTreeMap;
use std::sync::Arc;

/// What is kept of a principal: what its sign-ins said, and when the latest
/// of them was made (the session's `auth_time`; 0 for one that names none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Kept {
    seen: Identity,
    at: i64,
}

pub(super) type Identities = BTreeMap<String, Kept>;

/// ACCESS-72: the email kept of `principal`'s sign-in, if any — what names
/// their own organization ([`super::personal`]).
pub(super) fn email_of<'a>(kept: &'a Identities, principal: &str) -> Option<&'a str> {
    kept.get(principal)?.seen.email.as_deref()
}

pub(super) fn load(conn: &rusqlite::Connection) -> rusqlite::Result<Identities> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS member_identities (
        principal TEXT PRIMARY KEY NOT NULL, username TEXT, email TEXT, provider TEXT, method TEXT, signed_in_at INTEGER NOT NULL DEFAULT 0)",
    )?;
    let mut kept = Identities::new();
    let mut stmt = conn.prepare("SELECT principal,username,email,provider,method,signed_in_at FROM member_identities")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let seen = Identity { username: row.get(1)?, email: row.get(2)?, provider: row.get(3)?, method: row.get(4)? }.fit();
        if !seen.is_empty() {
            kept.insert(row.get(0)?, Kept { seen, at: row.get(5)? });
        }
    }
    Ok(kept)
}

/// Text fit to keep and to show: trimmed, not empty, at most 254 bytes (an
/// address's own limit), no control character.
fn fit(text: Option<String>) -> Option<String> {
    let s = text.as_deref()?.trim();
    (!s.is_empty() && s.len() <= 254 && !s.chars().any(char::is_control)).then(|| s.to_owned())
}

/// Whether `principal` is a key: it signs in as itself, with no provider's word.
fn is_key(principal: &str) -> bool {
    principal.starts_with("key:") || principal.starts_with("nostr:")
}

impl Identity {
    /// Each field fit to show, or dropped; an email is one with an `@` and no space.
    pub(crate) fn fit(self) -> Self {
        Self {
            username: fit(self.username),
            email: fit(self.email).filter(|e| e.contains('@') && !e.contains(char::is_whitespace)),
            provider: fit(self.provider),
            method: fit(self.method),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.username.is_none() && self.email.is_none() && self.provider.is_none() && self.method.is_none()
    }
}

impl Kept {
    /// What is kept once a sign-in made at `at` said `seen`: a sign-in no
    /// older than the kept one puts what it carries over it; an older one
    /// fills only what is missing.
    fn with(&self, seen: &Identity, at: i64) -> Kept {
        let newer = at >= self.at;
        let pick = |new: &Option<String>, old: &Option<String>| match (new, old) {
            (Some(n), Some(o)) => Some(if newer { n.clone() } else { o.clone() }),
            (n, o) => n.clone().or_else(|| o.clone()),
        };
        Kept {
            seen: Identity {
                username: pick(&seen.username, &self.seen.username),
                email: pick(&seen.email, &self.seen.email),
                provider: pick(&seen.provider, &self.seen.provider),
                method: pick(&seen.method, &self.seen.method),
            },
            at: at.max(self.at),
        }
    }
}

impl Store {
    /// What is kept of how `principal` signs in; `None` when nothing is.
    pub(crate) fn member_identity(&self, principal: &str) -> Option<Identity> {
        self.tickets.read().expect("store lock poisoned").member_identities.get(principal).map(|k| k.seen.clone())
    }

    /// What `principal` would be kept as, once a sign-in made at `at` said
    /// `seen` — or `None` when that is what is kept already.
    fn identity_moved(&self, principal: &str, seen: &Identity, at: i64) -> Option<Kept> {
        let cache = self.tickets.read().expect("store lock poisoned");
        let kept = cache.member_identities.get(principal);
        let next = kept.map_or_else(|| Kept { seen: seen.clone(), at }, |k| k.with(seen, at));
        (kept != Some(&next)).then_some(next)
    }

    /// Notes what a verified sign-in said of `principal`: `said` answers
    /// what, and when the sign-in was made. It is not asked for a key, which
    /// is most calls. A call whose sign-in says what is kept already reads
    /// the cache and writes nothing; one that moves something is kept behind
    /// the call, which does not wait.
    ///
    /// ACCESS-72: and when the person's own organization still has the
    /// name the service made and an email is known — this sign-in's or a
    /// kept one — it is named by it behind the call too, after the keep
    /// ([`Store::name_own_org`]): once, so later calls read the cache alone.
    pub(crate) fn observe_member_identity(self: &Arc<Self>, principal: &str, said: impl FnOnce() -> (Identity, i64)) {
        if is_key(principal) {
            return;
        }
        let (seen, at) = said();
        let seen = seen.fit();
        let moved = !seen.is_empty() && self.identity_moved(principal, &seen, at).is_some();
        let emailed = seen.email.is_some() || self.member_identity(principal).is_some_and(|k| k.email.is_some());
        let naming = emailed && self.names_unmade(principal);
        if !moved && !naming {
            return;
        }
        let (store, principal) = (self.clone(), principal.to_owned());
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(async move {
                if moved {
                    store.keep_member_identity(principal.clone(), seen, at).await;
                }
                if naming {
                    store.name_own_org(&principal).await;
                }
            });
        }
    }

    /// The write behind [`Store::observe_member_identity`]: `seen` put over
    /// what is kept of `principal`, in the file and the cache.
    pub(crate) async fn keep_member_identity(&self, principal: String, seen: Identity, at: i64) {
        let seen = seen.fit();
        if is_key(&principal) || seen.is_empty() {
            return;
        }
        let serial = self.serial().await;
        // Asked under the write's guard: another call of the same sign-in
        // may have kept it meanwhile.
        let Some(next) = self.identity_moved(&principal, &seen, at) else { return };
        let saved = self
            .write(
                serial,
                move |tx| {
                    tx.execute(
                        "INSERT INTO member_identities (principal,username,email,provider,method,signed_in_at) VALUES (?1,?2,?3,?4,?5,?6)
                         ON CONFLICT(principal) DO UPDATE SET username=?2, email=?3, provider=?4, method=?5, signed_in_at=?6",
                        (&principal, &next.seen.username, &next.seen.email, &next.seen.provider, &next.seen.method, next.at),
                    )?;
                    Ok((principal, next))
                },
                |cache, (p, next)| {
                    cache.member_identities.insert(p.clone(), next.clone());
                },
                |_, (), _| (),
            )
            .await;
        if let Err(e) = saved {
            tracing::warn!("could not keep how a member signs in: {e}");
        }
    }
}
