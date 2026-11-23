//! ACCESS-66: the **access requests store** — a principal's request for a
//! role in an organization (owner, 2026-11-22: "Users should be able to
//! request specific permissions from the org"), and what became of it.
//!
//! **Behind the cache, as teams are** ([`super::teams`]): read whole when
//! the store opens ([`load`]), kept in [`Requests`] beside the tickets, read
//! from there; every write commits in one transaction, then moves the cache.
//!
//! **Stored** in one table, `access_requests`, made where it is missing at
//! open ([`migrate`]) — a table no derived state reads, so no stored form
//! moves. A request names its organization by its row, as a team does: a
//! rename carries it, and the organization's delete takes it
//! ([`Store::delete_org`]). One open request per principal, organization and
//! role (a unique index over the open ones); at most [`OPEN_MAX`] open a
//! principal.
//!
//! **The rule.** A request is made, read and withdrawn by its principal
//! (the caller's own principal, which the activation passes); it is read
//! and decided by an admin of its organization or of `*` — the proof
//! ([`Authority`]) is checked here under the write lock. An approval is the
//! store's grant ([`Store::grant`]'s checks, its personal organization) and
//! the request's close, in one transaction; where the requester holds another
//! role on the scope it answers [`Approval::Held`] and writes nothing, unless
//! told to replace it.

use super::*;
use crate::address::OrgId;
use crate::members::{AccessRequest, Grant, Role, Scope};
use crate::vocab::{GrantedBy, Grantee, Principal, RequestId, RequestState};
use rusqlite::{params, Connection};

/// The most open requests one principal holds at once.
pub const OPEN_MAX: usize = 16;

pub(super) const TABLE: &str = "
        CREATE TABLE IF NOT EXISTS access_requests (
            id            INTEGER PRIMARY KEY AUTOINCREMENT,
            principal     TEXT NOT NULL,
            name          TEXT,
            org           INTEGER NOT NULL,
            role          TEXT NOT NULL,
            note          TEXT,
            state         TEXT NOT NULL,
            asked_at      INTEGER NOT NULL,
            decided_at    INTEGER,
            decided_by    TEXT,
            decided_by_name TEXT,
            decision_note TEXT,
            granted_scope TEXT
        );
        CREATE UNIQUE INDEX IF NOT EXISTS access_requests_open ON access_requests (principal, org, role) WHERE state = 'open';
    ";

/// A file without the table gains it, empty, on open — a no-op once it is
/// there. Returns whether it was made.
pub(crate) fn migrate(conn: &mut Connection) -> anyhow::Result<bool> {
    let had: bool =
        conn.query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'access_requests'", [], |r| r.get::<_, i64>(0).map(|n| n > 0))?;
    if had {
        return Ok(false);
    }
    conn.execute_batch(TABLE)?;
    tracing::warn!("ACCESS-66: the file gained the access_requests table, empty, durably");
    Ok(true)
}

/// One request as the cache keeps it.
#[derive(Debug, Clone)]
pub(super) struct Record {
    principal: Principal,
    name: Option<String>,
    /// Its organization's row ([`super::shortcodes::Registry`]).
    pub(super) org: i64,
    role: Role,
    note: Option<String>,
    state: RequestState,
    asked_at: i64,
    decided_at: Option<i64>,
    decided_by: Option<GrantedBy>,
    decided_by_name: Option<String>,
    decision_note: Option<String>,
    granted_scope: Option<Scope>,
}

/// Every request, by id.
#[derive(Debug, Default)]
pub(super) struct Requests {
    pub(super) by_id: BTreeMap<u64, Record>,
}

/// Why a request is not there — and the words for one a caller may not see.
pub fn no_request(id: RequestId) -> String {
    format!("no request {id}")
}

fn refused(why: String) -> StoreError {
    StoreError::Invalid(format!("{why} (nothing written)"))
}

/// Every row as stored — what a start reads. A row in no form a request
/// holds is held nowhere and said once.
pub(super) fn load(conn: &Connection) -> rusqlite::Result<Requests> {
    let mut out = Requests::default();
    let mut refused = Vec::new();
    let mut stmt = conn.prepare(
        "SELECT id, principal, name, org, role, note, state, asked_at, decided_at, decided_by, decision_note, granted_scope, decided_by_name FROM access_requests ORDER BY id",
    )?;
    let mut rows = stmt.query([])?;
    while let Some(r) = rows.next()? {
        let id: i64 = r.get(0)?;
        let (principal, role, state, by, scope): (String, String, String, Option<String>, Option<String>) = (r.get(1)?, r.get(4)?, r.get(6)?, r.get(9)?, r.get(11)?);
        let decided_by = by.as_deref().map(GrantedBy::try_from).transpose();
        let granted_scope = scope.as_deref().map(|s| Scope::stored(s).ok_or(())).transpose();
        match (RequestId::stored(id), principal.parse::<Principal>(), role.parse::<Role>(), state.parse::<RequestState>(), decided_by, granted_scope) {
            (Some(_), Ok(principal), Ok(role), Ok(state), Ok(decided_by), Ok(granted_scope)) => {
                let record = Record {
                    principal,
                    name: r.get(2)?,
                    org: r.get(3)?,
                    role,
                    note: r.get(5)?,
                    state,
                    asked_at: r.get(7)?,
                    decided_at: r.get(8)?,
                    decided_by,
                    decided_by_name: r.get(12)?,
                    decision_note: r.get(10)?,
                    granted_scope,
                };
                out.by_id.insert(id as u64, record);
            }
            _ => refused.push(format!("request {id}")),
        }
    }
    if !refused.is_empty() {
        tracing::warn!("ACCESS-66: {} stored request row(s) in no form a request holds, held nowhere — {}", refused.len(), refused.join("; "));
    }
    Ok(out)
}

/// A request as [`AccessRequest`] says it — its organization by its name
/// now; `None` for one whose organization is gone.
fn card(cache: &Cache, id: u64, r: &Record) -> Option<AccessRequest> {
    Some(AccessRequest {
        id: RequestId::stored(id as i64)?,
        principal: Some(r.principal.clone()),
        member: None,
        name: r.name.clone(),
        org: cache.shortcodes.orgs.get(&r.org)?.clone(),
        role: r.role,
        note: r.note.clone(),
        state: r.state,
        asked_at: r.asked_at,
        decided_at: r.decided_at,
        decided_by: r.decided_by.clone(),
        decided_by_member: None,
        decided_by_name: r.decided_by_name.clone(),
        decision_note: r.decision_note.clone(),
        granted_scope: r.granted_scope.clone(),
    })
}

/// The request `id`, or the refusal that does not say whether there is one.
fn named(cache: &Cache, id: RequestId) -> Result<&Record, StoreError> {
    cache.requests.by_id.get(&id.get()).ok_or_else(|| StoreError::Invalid(no_request(id)))
}

/// A request that is not open, refused saying how it stands.
fn open(r: &Record, id: RequestId) -> Result<(), StoreError> {
    match r.state {
        RequestState::Open => Ok(()),
        state => Err(refused(format!("request {id} is {state}: only an open request is decided or withdrawn"))),
    }
}

/// The organization's row a scope lies in — `*` lies in none; a ticket's
/// scope, in its ticket's.
fn org_row_of(cache: &Cache, scope: &Scope) -> Option<i64> {
    let org = match scope {
        Scope::Everywhere => return None,
        Scope::Org(o) | Scope::Shortcode { org: o, .. } => o.clone(),
        Scope::Under(key) | Scope::Ticket(key) => cache.shortcodes.org(&cache.get(key.as_str())?.shortcode)?.clone(),
    };
    cache.shortcodes.org_named(org.as_str()).map(|(row, _)| row)
}

/// Admin on the request's organization (or on `*`): what reading it as an
/// admin, and deciding it, takes. Any other proof is answered as for a
/// request there is not.
fn deciding(cache: &Cache, by: &Authority, r: &Record, id: RequestId) -> Result<(), StoreError> {
    let org = cache.shortcodes.orgs.get(&r.org).ok_or_else(|| StoreError::Invalid(no_request(id)))?;
    let what = no_request(id);
    by.admin_on(&Scope::Org(org.clone()), &what).or_else(|_| by.admin_on(&Scope::Everywhere, &what)).map_err(|_| StoreError::Invalid(what))
}

/// One page of `matches`, newest first, strictly before `after`: the page,
/// the `after` that reads on, how many are beyond it.
fn page(cache: &Cache, after: Option<RequestId>, take: usize, matches: impl Fn(&Record) -> bool) -> (Vec<AccessRequest>, Option<RequestId>, u64) {
    let below = after.map_or(u64::MAX, RequestId::get);
    let mut hits = cache.requests.by_id.range(..below).rev().filter(|(_, r)| matches(r)).filter_map(|(id, r)| card(cache, *id, r));
    let rows: Vec<AccessRequest> = hits.by_ref().take(take).collect();
    let remaining = hits.count() as u64;
    let next = (remaining > 0).then(|| rows.last().map(|r| r.id)).flatten();
    (rows, next, remaining)
}

/// What a close writes: the request's new state, who and why, and where it
/// was granted.
#[derive(Clone)]
struct Close {
    id: u64,
    state: RequestState,
    at: i64,
    by: GrantedBy,
    /// The decider's display name, when it had one.
    by_name: Option<String>,
    note: Option<String>,
    scope: Option<Scope>,
}

impl Close {
    fn store(&self, tx: &rusqlite::Transaction<'_>) -> rusqlite::Result<usize> {
        tx.execute(
            "UPDATE access_requests SET state = ?2, decided_at = ?3, decided_by = ?4, decision_note = ?5, granted_scope = ?6, decided_by_name = ?7 WHERE id = ?1 AND state = 'open'",
            params![self.id as i64, self.state.as_str(), self.at, self.by.to_string(), self.note, self.scope.as_ref().map(Scope::text), self.by_name],
        )
    }

    fn put(self, cache: &mut Cache) -> Option<AccessRequest> {
        let r = cache.requests.by_id.get_mut(&self.id)?;
        (r.state, r.decided_at, r.decided_by, r.decided_by_name, r.decision_note, r.granted_scope) = (self.state, Some(self.at), Some(self.by), self.by_name, self.note, self.scope);
        let r = r.clone();
        card(cache, self.id, &r)
    }
}

/// ACCESS-66: what an approval did — granted and closed the request, or
/// found another role held where it would grant, and wrote nothing.
#[derive(Debug, Clone, PartialEq)]
pub enum Approval {
    Approved { request: AccessRequest, grant: Grant },
    /// The requester holds `role` on `scope`, another than the one asked:
    /// nothing granted, the request still open.
    Held { request: AccessRequest, role: Role, scope: Scope },
}

impl Store {
    /// ACCESS-66: `org` as it is called now — by its name or a name it had;
    /// `None` when it names no organization.
    pub fn org_now(&self, org: &OrgId) -> Option<OrgId> {
        self.tickets.read().expect("store lock poisoned").shortcodes.org_named(org.as_str()).map(|(_, o)| o.clone())
    }

    /// ACCESS-66: every organization's name now — what an admin's reach over
    /// the requests is asked of, one at a time.
    pub fn org_names(&self) -> Vec<OrgId> {
        self.tickets.read().expect("store lock poisoned").shortcodes.orgs.values().cloned().collect()
    }

    /// ACCESS-66: the request `id`, from the cache; `None` when there is
    /// none. Unnarrowed: the caller narrows it to the requester or to an
    /// admin of its organization before it says anything of it.
    pub fn access_request(&self, id: RequestId) -> Option<AccessRequest> {
        let cache = self.tickets.read().expect("store lock poisoned");
        cache.requests.by_id.get(&id.get()).and_then(|r| card(&cache, id.get(), r))
    }

    /// ACCESS-66: `principal`'s own requests, newest first, in `state` when
    /// given — one page of `take` strictly before `after`: the rows, the
    /// `after` that reads on, how many are beyond.
    pub fn access_requests_of(&self, principal: &Principal, state: Option<RequestState>, after: Option<RequestId>, take: usize) -> (Vec<AccessRequest>, Option<RequestId>, u64) {
        let cache = self.tickets.read().expect("store lock poisoned");
        page(&cache, after, take, |r| r.principal == *principal && state.is_none_or(|s| r.state == s))
    }

    /// ACCESS-66: the requests made to `orgs` (`None`: every organization —
    /// an admin of `*`'s), in `state`, newest first, paged as
    /// [`Store::access_requests_of`].
    pub fn access_requests_to(&self, orgs: Option<&[OrgId]>, state: RequestState, after: Option<RequestId>, take: usize) -> (Vec<AccessRequest>, Option<RequestId>, u64) {
        let cache = self.tickets.read().expect("store lock poisoned");
        let rows: Option<Vec<i64>> = orgs.map(|o| o.iter().filter_map(|o| cache.shortcodes.org_named(o.as_str()).map(|(row, _)| row)).collect());
        page(&cache, after, take, |r| r.state == state && rows.as_ref().is_none_or(|rows| rows.contains(&r.org)))
    }

    /// ACCESS-66: `principal` asks `org` for `role` — kept as an open
    /// request, or, when one for that role there is open already, that one
    /// with `note` (a later note replaces the earlier; none keeps it). Never
    /// admin; at most [`OPEN_MAX`] open a principal. Made by the principal
    /// itself: the activation passes the caller's own, and its name.
    pub async fn request_access(&self, principal: &Principal, name: Option<String>, org: &OrgId, role: Role, note: Option<String>) -> Result<AccessRequest, StoreError> {
        if role == Role::Admin {
            return Err(refused("admin is given by an admin, never asked for: ask for viewer, editor, deployer, chatter or agent_user".into()));
        }
        let serial = self.serial().await;
        let (row, again, kept_note) = {
            let cache = self.tickets.read().expect("store lock poisoned");
            let (row, _) = cache.shortcodes.org_named(org.as_str()).ok_or_else(|| StoreError::NoOrg(org.to_string()))?;
            let mine: Vec<(&u64, &Record)> = cache.requests.by_id.iter().filter(|(_, r)| r.principal == *principal && r.state == RequestState::Open).collect();
            match mine.iter().find(|(_, r)| r.org == row && r.role == role) {
                Some((id, r)) => (row, Some(**id), note.clone().or_else(|| r.note.clone())),
                None if mine.len() >= OPEN_MAX => {
                    return Err(refused(format!(
                        "{} requests are open, the most one principal holds: withdraw one (members.access.withdraw --id I) before asking again",
                        mine.len()
                    )))
                }
                None => (row, None, note.clone()),
            }
        };
        let at = chrono::Utc::now().timestamp();
        let (p, n, k, who) = (principal.clone(), name.clone(), kept_note.clone(), principal.clone());
        self.write(
            serial,
            move |tx| match again {
                Some(id) => {
                    tx.execute("UPDATE access_requests SET note = ?2 WHERE id = ?1", params![id as i64, k])?;
                    Ok(id)
                }
                None => {
                    tx.execute(
                        "INSERT INTO access_requests (principal, name, org, role, note, state, asked_at) VALUES (?1, ?2, ?3, ?4, ?5, 'open', ?6)",
                        params![p.as_str(), n, row, role.as_str(), k, at],
                    )?;
                    Ok(tx.last_insert_rowid() as u64)
                }
            },
            move |cache, id| {
                let requests = &mut cache.requests.by_id;
                match requests.get_mut(id) {
                    Some(r) => r.note = kept_note,
                    None => {
                        let record = Record {
                            principal: who,
                            name,
                            org: row,
                            role,
                            note: kept_note,
                            state: RequestState::Open,
                            asked_at: at,
                            decided_at: None,
                            decided_by: None,
                            decided_by_name: None,
                            decision_note: None,
                            granted_scope: None,
                        };
                        requests.insert(*id, record);
                    }
                }
                let r = cache.requests.by_id.get(id).cloned().expect("just put");
                card(cache, *id, &r)
            },
            move |_, request, _| request,
        )
        .await?
        .ok_or_else(|| StoreError::NoOrg(org.to_string()))
    }

    /// ACCESS-66: `principal` takes its open request `id` back — closed as
    /// `withdrawn`. Another's request is answered as one there is not.
    pub async fn withdraw_access(&self, principal: &Principal, name: Option<String>, id: RequestId) -> Result<AccessRequest, StoreError> {
        let serial = self.serial().await;
        {
            let cache = self.tickets.read().expect("store lock poisoned");
            let r = named(&cache, id).and_then(|r| if r.principal == *principal { Ok(r) } else { Err(StoreError::Invalid(no_request(id))) })?;
            open(r, id)?;
        }
        let close = Close { id: id.get(), state: RequestState::Withdrawn, at: chrono::Utc::now().timestamp(), by: GrantedBy::Principal(principal.clone()), by_name: name, note: None, scope: None };
        self.close_request(serial, close, None).await.map(|(request, _)| request)
    }

    /// ACCESS-66: an admin declines the open request `id`, `note` saying
    /// why. By `by`: the system, or admin on the request's organization or
    /// on `*` ([`crate::access::AdminOf`]); any other proof is answered as
    /// for a request there is not. `decided_by` signs it, under its display
    /// name when it has one.
    pub async fn decline_access(&self, by: impl Into<Authority>, id: RequestId, note: Option<String>, decided_by: (GrantedBy, Option<String>)) -> Result<AccessRequest, StoreError> {
        let (decided_by, by_name) = decided_by;
        let by = by.into();
        let serial = self.serial().await;
        {
            let cache = self.tickets.read().expect("store lock poisoned");
            let r = named(&cache, id)?;
            deciding(&cache, &by, r, id)?;
            open(r, id)?;
        }
        let close = Close { id: id.get(), state: RequestState::Declined, at: chrono::Utc::now().timestamp(), by: decided_by, by_name, note, scope: None };
        self.close_request(serial, close, None).await.map(|(request, _)| request)
    }

    /// ACCESS-66: an admin approves the open request `id` — the role granted
    /// on `scope` (the organization, when not given; else a scope inside it)
    /// as [`Store::grant`] grants it, and the request closed as `granted`, in
    /// one transaction. `by` decides as for [`Store::decline_access`]; `on`
    /// is admin on exactly the scope granted on (the system's, or an
    /// [`crate::access::AdminOf`] it). A role the requester holds there
    /// already, another than the one asked, is replaced only when `replace`:
    /// else [`Approval::Held`], nothing written, the request open.
    pub async fn approve_access(
        &self,
        by: impl Into<Authority>,
        on: impl Into<Authority>,
        id: RequestId,
        scope: Option<Scope>,
        replace: bool,
        decided_by: (GrantedBy, Option<String>),
    ) -> Result<Approval, StoreError> {
        let ((by, on), (decided_by, by_name)) = ((by.into(), on.into()), decided_by);
        let serial = self.serial().await;
        let (grant, making) = {
            let cache = self.tickets.read().expect("store lock poisoned");
            let r = named(&cache, id)?;
            deciding(&cache, &by, r, id)?;
            open(r, id)?;
            let org = cache.shortcodes.orgs.get(&r.org).cloned().ok_or_else(|| StoreError::Invalid(no_request(id)))?;
            let scope = scope.unwrap_or_else(|| Scope::Org(org.clone()));
            if org_row_of(&cache, &scope) != Some(r.org) {
                return Err(refused(format!("{scope} is not in {org}: a request to {org} is granted on {org}: or on a scope inside it")));
            }
            on.grants_on(&scope)?;
            if let Some(held) = cache.members.get(r.principal.as_str(), &scope).filter(|g| g.role != r.role && !replace) {
                let request = card(&cache, id.get(), r).ok_or_else(|| StoreError::Invalid(no_request(id)))?;
                return Ok(Approval::Held { request, role: held.role, scope });
            }
            let grant = Grant { principal: Grantee::Principal(r.principal.clone()), scope, role: r.role, granted_by: decided_by.clone(), at: chrono::Utc::now().timestamp() };
            // Store::grant's own checks (V2-41): an owner stays editor in their
            // own organization, and a first grant makes theirs.
            if let Some(why) = personal::grant_refused(&cache, &grant) {
                return Err(StoreError::Invalid(why));
            }
            let making = personal::plan(&cache, personal::reached(&cache, &grant.principal), personal::next_row(&cache), &[]);
            (grant, making)
        };
        let close = Close { id: id.get(), state: RequestState::Granted, at: grant.at, by: decided_by, by_name, note: None, scope: Some(grant.scope.clone()) };
        let (request, grant) = self.close_request(serial, close, Some((grant, making))).await?;
        Ok(Approval::Approved { request, grant: grant.expect("an approval grants") })
    }

    /// The close of a request — with a grant, an approval's — committed in
    /// one transaction, then the cache moved.
    async fn close_request(&self, serial: OwnedMutexGuard<()>, close: Close, granting: Option<(Grant, Vec<personal::Making>)>) -> Result<(AccessRequest, Option<Grant>), StoreError> {
        let id = close.id;
        let stored = granting.as_ref().map(|(g, m)| (g.clone(), m.clone()));
        let closed = self
            .write(
                serial,
                move |tx| {
                    let made = match &stored {
                        Some((g, mine)) => {
                            members::store(tx, g)?;
                            personal::keep(tx, mine)?
                        }
                        None => Vec::new(),
                    };
                    match close.store(tx)? {
                        1 => Ok((close, made)),
                        _ => Err(StoreError::Invalid(format!("request {id} moved while it was decided (nothing written)"))),
                    }
                },
                move |cache, (close, made)| {
                    let grant = granting.map(|(g, making)| {
                        cache.members.put(g.clone());
                        personal::put(cache, making, made);
                        g
                    });
                    (close.clone().put(cache), grant)
                },
                move |_, answer, _| answer,
            )
            .await?;
        match closed {
            (Some(request), grant) => Ok((request, grant)),
            (None, _) => Err(StoreError::Invalid(no_request(RequestId::stored(id as i64).expect("a kept id")))),
        }
    }
}
