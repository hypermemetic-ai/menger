//! V2-41: **a person's own organization**. Owner, 2026-11-04: *"automatically
//! create an organization that belongs to the user. users can join other orgs
//! but they always have their personal org, and they are always editor inside
//! it. this happens after being accepted onto the platform"*.
//!
//! **Accepted** is the first grant a person holds: one to them by name
//! (`members grant`, `auth grant`, `orgs create --admin`), one to a team they
//! are in, or being added to a team that holds one. The write that keeps it
//! also makes the organization, in its own transaction: the row in `orgs`,
//! its owner in `personal_orgs`, its first epic, and the owner's `admin` on
//! it (signed [`GrantedBy::Personal`]; ACCESS-79 — `editor` before it). A person is a principal of `idp`,
//! `oidc` or `nostr`; an agent's key (`key`, `apikey`) gets none.
//!
//! **Its name** is the owner's email (ACCESS-72; owner, 2026-12-01: *"we
//! want a users organization to be their email, users should be allowed to
//! rename their org"*), lower case, as soon as the service knows it from
//! their sign-in (ACCESS-69, [`super::member_identity`]); `-2`, `-3`, … after
//! it when another organization has or had that name. Until then — a person
//! whose sign-in carries no email, or one accepted before they signed in —
//! it is the owner's principal, hashed: `u-` and the first 10 hex of its
//! SHA-256 (`u-3f9a02c1d4`), longer when that is taken (60 hex at most), and `personal_orgs`
//! marks it as the name the service made (`made`). The owner's next sign-in
//! that carries an email renames it, once, as [`Store::rename_org`] does —
//! the old name an alias that still resolves. Any rename clears the mark,
//! so a name the owner or an admin gave is never replaced; an organization
//! from before the mark is read as made while its name is a hash of its
//! owner's. The owner may rename it (`orgs.rename`, ACCESS-72), as an
//! admin may.
//!
//! **Always admin** (ACCESS-79; owner, 2026-12-11: *"make sure users have
//! direct access to their personal organizations as admin. backfill that
//! behavior"* — V2-41 said editor): the owner holds `admin` on it by a grant
//! to them by name; a grant to them there below admin is refused, a revoke
//! of theirs there is refused; the organization is never deleted. Everything
//! else is any organization's — the owner gives roles in it as any
//! organization's admin does, and holds nothing outside it by it.
//!
//! **Backfilled** ([`Store::ensure_personal_orgs`]): at every start, each
//! person holding a grant and no organization of their own is given one —
//! the first start of this build makes everyone's; a later one finds none.
//! ACCESS-79 ([`Store::ensure_owners_admin`]): and each owner who holds less
//! than admin on theirs (V2-41's editor, or nothing) is given admin, once.
//!
//! **At registration and at sign-in** (ACCESS-77; owner, 2026-12-08, asked
//! whether to label people with none or make it at sign-up: "Org on
//! sign-up"). A person the identity provider lists as registered
//! ([`Store::keep_registered_accounts`]) and a person who signs in
//! ([`Store::ensure_own_org`], from `Access::notice`) is given theirs at
//! once, named by the email the registration or the sign-in carries. That
//! grant is **not acceptance**: the access layer leaves the
//! [`GrantedBy::Personal`] grant out of what decides waiting, so a person
//! holding only it is still waiting for an admin (`members.requests`,
//! `auth.waiting`), and the users page shows it as their own organization,
//! not as access given (`members.directory`'s `personal`).

use super::shortcodes::{Era, Registry};
use super::*;
use crate::address::{EpicName, OrgId};
use crate::members::{Grant, Role, Scope};
use crate::vocab::{GrantedBy, Grantee, Principal};
use rusqlite::params;
use sha2::{Digest, Sha256};

/// Each personal organization's owner. Additive: an older build never reads
/// it, and a file gains it at its first personal organization.
/// ACCESS-72: `made` — 1 while the name is the one the service made, 0
/// once renamed, NULL for a row from before the column (read by its name).
const TABLE: &str = "
        CREATE TABLE IF NOT EXISTS personal_orgs (
            org       INTEGER PRIMARY KEY REFERENCES orgs (id),
            principal TEXT NOT NULL UNIQUE,
            made      INTEGER
        );
    ";

/// The table, and ACCESS-72's column on a file from before it.
fn ensure_table(conn: &rusqlite::Connection) -> rusqlite::Result<()> {
    conn.execute_batch(TABLE)?;
    let has: i64 = conn.query_row("SELECT count(*) FROM pragma_table_info('personal_orgs') WHERE name = 'made'", [], |row| row.get(0))?;
    if has == 0 {
        conn.execute_batch("ALTER TABLE personal_orgs ADD COLUMN made INTEGER")?;
    }
    Ok(())
}

/// ACCESS-72: whether `name` is one [`personal_name`] makes of `principal`.
fn made_of(principal: &str, name: &OrgId) -> bool {
    (10..=64).step_by(2).any(|n| personal_name(principal, n) == *name)
}

/// ACCESS-72: the name an email gives an organization — the email, lower
/// case, then `-2`, `-3`, … up to `-99` after it — the first `free` takes;
/// `None` for an email no organization's name can be.
pub(super) fn email_name(email: &str, free: impl Fn(&OrgId) -> bool) -> Option<OrgId> {
    let email = email.trim().to_ascii_lowercase();
    std::iter::once(email.clone())
        .chain((2..=99).map(|n| format!("{email}-{n}")))
        .filter_map(|n| OrgId::new(&n).ok())
        .find(|o| free(o))
}

/// Whether `principal` is a person's (`idp`, `oidc`, `nostr`) — not an
/// agent's key.
pub fn is_person(principal: &str) -> bool {
    matches!(principal.split_once(':').map(|(issuer, _)| issuer), Some("idp" | "oidc" | "nostr"))
}

/// The name a person's organization takes: `u-` and the first `hex` hex
/// digits of the SHA-256 of their principal.
pub fn personal_name(principal: &str, hex: usize) -> OrgId {
    let digest: String = Sha256::digest(principal.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    OrgId::new(&format!("u-{}", &digest[..hex.min(digest.len())])).expect("u- and hex is an organization's name")
}

/// The owners, as the file holds them (none before the first).
pub(super) fn load(conn: &rusqlite::Connection, r: &mut Registry) -> rusqlite::Result<()> {
    let present: i64 = conn.query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'personal_orgs'", [], |row| row.get(0))?;
    if present == 0 {
        return Ok(());
    }
    ensure_table(conn)?;
    let mut stmt = conn.prepare("SELECT org, principal, made FROM personal_orgs")?;
    let rows = stmt.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, Option<i64>>(2)?)))?;
    for row in rows {
        let (org, principal, made) = row?;
        let made = made.map_or_else(|| r.orgs.get(&org).is_some_and(|name| made_of(&principal, name)), |m| m != 0);
        if made {
            r.made.insert(org);
        }
        r.owners.insert(org, principal);
    }
    Ok(())
}

impl Registry {
    /// The owner of the organization `org` names, when it is someone's own.
    pub(super) fn owner_of(&self, org: &OrgId) -> Option<&str> {
        let (row, _) = self.org_named(org.as_str())?;
        self.owners.get(&row).map(String::as_str)
    }

    fn owns_one(&self, principal: &str) -> bool {
        self.owners.values().any(|p| p == principal)
    }

    /// ACCESS-72: the row of `principal`'s own organization while its name
    /// is still the one the service made.
    fn made_for(&self, principal: &str) -> Option<i64> {
        self.made.iter().copied().find(|row| self.owners.get(row).is_some_and(|p| p == principal))
    }
}

/// One personal organization to make.
#[derive(Debug, Clone)]
pub(super) struct Making {
    row: i64,
    org: OrgId,
    owner: String,
    grant: Grant,
    /// ACCESS-72: named by the service (`u-…`), not by an email.
    made: bool,
}

/// What made each: its epic's row and when.
pub(super) type Made = Vec<(i64, i64)>;

/// The organizations to make for `principals`: each person among them with
/// none, once, in rows from `first_row` on, named apart from every
/// organization there is and from `taken`.
pub(super) fn plan(cache: &Cache, principals: impl IntoIterator<Item = String>, first_row: i64, taken: &[OrgId]) -> Vec<Making> {
    plan_named(cache, principals.into_iter().map(|p| (p, None)), first_row, taken)
}

/// ACCESS-77: [`plan`], each person with the email their registration or
/// sign-in said — what names theirs when the service has kept none of them.
pub(super) fn plan_named(cache: &Cache, principals: impl IntoIterator<Item = (String, Option<String>)>, first_row: i64, taken: &[OrgId]) -> Vec<Making> {
    let r = &cache.shortcodes;
    let mut out: Vec<Making> = Vec::new();
    for (owner, said) in principals {
        if !is_person(&owner) || r.owns_one(&owner) || out.iter().any(|m| m.owner == owner) {
            continue;
        }
        let Ok(principal) = owner.parse::<Principal>() else { continue };
        let free = |o: &OrgId| r.taken_name(o).is_none() && !taken.contains(o) && !out.iter().any(|m| m.org == *o);
        // ACCESS-72: by the email, when a sign-in has said it already.
        // ACCESS-77: else by the one the registration or the sign-in said.
        let email = member_identity::email_of(&cache.member_identities, &owner).or(said.as_deref()).and_then(|e| email_name(e, free));
        let made = email.is_none();
        // ACCESS-72: at most 60 hex, so `u-` and it stay a name every
        // release opens a file by (`OrgId::is_plain`: 63 at most).
        let Some(org) = email.or_else(|| (10..=60).step_by(2).map(|n| personal_name(&owner, n)).find(free)) else { continue };
        let grant = Grant {
            principal: Grantee::Principal(principal),
            scope: Scope::Org(org.clone()),
            role: Role::Admin,
            granted_by: GrantedBy::Personal,
            at: chrono::Utc::now().timestamp(),
        };
        out.push(Making { row: first_row + out.len() as i64, org, owner, grant, made });
    }
    out
}

/// The next organization's row.
pub(super) fn next_row(cache: &Cache) -> i64 {
    cache.shortcodes.orgs.keys().next_back().map_or(1, |last| last + 1)
}

/// Keeps `making` in the caller's transaction: each organization, its
/// owner, its first epic and the owner's admin grant.
pub(super) fn keep(tx: &rusqlite::Transaction<'_>, making: &[Making]) -> rusqlite::Result<Made> {
    if making.is_empty() {
        return Ok(Vec::new());
    }
    ensure_table(tx)?;
    for m in making {
        tx.execute("INSERT INTO orgs (id, name) VALUES (?1, ?2)", params![m.row, m.org.as_str()])?;
        tx.execute("INSERT INTO personal_orgs (org, principal, made) VALUES (?1, ?2, ?3)", params![m.row, m.owner, i64::from(m.made)])?;
        members::store(tx, &m.grant)?;
    }
    super::shortcodes::ensure_eras(tx)?;
    making
        .iter()
        .map(|m| tx.query_row("SELECT id, created_unix FROM eras WHERE org = ?1 ORDER BY id LIMIT 1", [m.row], |r| Ok((r.get(0)?, r.get(1)?))))
        .collect()
}

/// The cache moved as [`keep`] moved the file.
pub(super) fn put(cache: &mut Cache, making: Vec<Making>, made: &Made) {
    for (m, (era, created)) in making.into_iter().zip(made) {
        cache.shortcodes.orgs.insert(m.row, m.org);
        cache.shortcodes.owners.insert(m.row, m.owner);
        if m.made {
            cache.shortcodes.made.insert(m.row);
        }
        cache.shortcodes.eras.insert(*era, Era::new(m.row, EpicName::genesis(), *created));
        cache.members.put(m.grant);
    }
}

/// ACCESS-72: the organization of row `row` renamed, in the caller's
/// transaction — no longer the name the service made, if it is a person's.
pub(super) fn renamed(tx: &rusqlite::Transaction<'_>, row: i64) -> rusqlite::Result<()> {
    let present: i64 = tx.query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'personal_orgs'", [], |r| r.get(0))?;
    if present > 0 {
        ensure_table(tx)?;
        tx.execute("UPDATE personal_orgs SET made = 0 WHERE org = ?1", [row])?;
    }
    Ok(())
}

/// Who a grant to `to` reaches: the principal, or a team's members.
pub(super) fn reached(cache: &Cache, to: &Grantee) -> Vec<String> {
    match to {
        Grantee::Principal(p) => vec![p.as_str().to_string()],
        Grantee::Team(t) => cache.members.records.get(t).map(|r| r.members.keys().cloned().collect()).unwrap_or_default(),
        Grantee::Everyone => Vec::new(),
    }
}

/// Why `g` may not be kept, when it would leave an owner below admin in
/// their own organization (ACCESS-79).
pub(super) fn grant_refused(cache: &Cache, g: &Grant) -> Option<String> {
    let (Grantee::Principal(p), Scope::Org(org)) = (&g.principal, &g.scope) else { return None };
    let owner = cache.shortcodes.owner_of(org)?;
    (owner == p.as_str() && g.role != Role::Admin).then(|| format!("{org} is {p}'s own organization: they are always admin in it — nothing less is granted there (nothing written)"))
}

/// Why a revoke on `scope` of `principal` is refused: `None` when it is no
/// owner's grant in their own organization, which is never revoked
/// (ACCESS-79: admin; V2-41 put editor back in its place).
pub(super) fn revoke_refused(cache: &Cache, principal: &Grantee, scope: &Scope) -> Option<String> {
    let (Grantee::Principal(p), Scope::Org(org)) = (principal, scope) else { return None };
    if cache.shortcodes.owner_of(org)? != p.as_str() {
        return None;
    }
    cache.members.get(p.as_str(), scope)?;
    Some(format!("{org} is {p}'s own organization: they are always admin in it, and that is not revoked (nothing written)"))
}

/// ACCESS-79: the admin each owner lacks on their own organization — one
/// grant to them by name for each who holds less there, or nothing.
fn raising(cache: &Cache) -> Vec<Grant> {
    let r = &cache.shortcodes;
    let at = chrono::Utc::now().timestamp();
    r.owners
        .iter()
        .filter_map(|(row, owner)| {
            let scope = Scope::Org(r.orgs.get(row)?.clone());
            if cache.members.get(owner, &scope).is_some_and(|g| g.role == Role::Admin) {
                return None;
            }
            Some(Grant { principal: Grantee::Principal(owner.parse().ok()?), scope, role: Role::Admin, granted_by: GrantedBy::Personal, at })
        })
        .collect()
}

impl Store {
    /// V2-41: whether `org` is a person's own — named, never defaulted to:
    /// a call that leaves the organization out goes to the one shared
    /// organization the caller holds a role in.
    pub fn is_personal(&self, org: &OrgId) -> bool {
        self.tickets.read().expect("store lock poisoned").shortcodes.owner_of(org).is_some()
    }

    /// ACCESS-72: whose own organization `org` (any name of it) is — the
    /// principal it was made for; `None` for any other.
    pub fn owner_of(&self, org: &OrgId) -> Option<String> {
        self.tickets.read().expect("store lock poisoned").shortcodes.owner_of(org).map(str::to_string)
    }

    /// ACCESS-72: whether `principal` has an organization of their own
    /// still named as the service made it — what a sign-in that carries an
    /// email ([`Store::name_own_org`]) renames. From the cache.
    pub(crate) fn names_unmade(&self, principal: &str) -> bool {
        self.tickets.read().expect("store lock poisoned").shortcodes.made_for(principal).is_some()
    }

    /// ACCESS-72: `principal`'s own organization named by the email kept
    /// of their sign-in, while its name is still the one the service made —
    /// once: the rename clears the mark. As the store's own upkeep, at a
    /// verified sign-in (never a caller's write). The organization renamed,
    /// or `None`: no such organization, no email, no name the email can
    /// give, or another call named it first.
    pub(crate) async fn name_own_org(&self, principal: &str) -> Option<crate::orgs::Org> {
        let (row, from, to) = {
            let cache = self.tickets.read().expect("store lock poisoned");
            let r = &cache.shortcodes;
            let row = r.made_for(principal)?;
            let email = member_identity::email_of(&cache.member_identities, principal)?;
            let to = email_name(email, |o| r.taken_name(o).is_none() || r.aliases.get(o.as_str()) == Some(&row))?;
            (row, r.orgs.get(&row)?.to_string(), to)
        };
        let still = move |r: &Registry, at: i64, _: &OrgId| match at == row && r.made.contains(&row) {
            true => Ok(()),
            false => Err(StoreError::Invalid("named already".into())),
        };
        self.rename_as(&from, to.as_str(), false, still).await.ok()
    }

    /// V2-41: each person who holds a grant — by name or through a team —
    /// or is one of `admins` (this start's `--admin`), and has no
    /// organization of their own, given one, in one transaction (the module
    /// docs). The organizations made; none when everyone has theirs. As the
    /// store's [`System`]: the server's own upkeep, at its open.
    ///
    /// ACCESS-77: and each person registered with the identity provider
    /// ([`Store::keep_registered_accounts`]), named by their registration's
    /// email.
    pub async fn ensure_personal_orgs(&self, _sys: &System, admins: &[String]) -> Result<Vec<OrgId>, StoreError> {
        let registered = self.registered_people();
        let serial = self.serial().await;
        let making = {
            let cache = self.tickets.read().expect("store lock poisoned");
            let mut who: Vec<(String, Option<String>)> = admins.iter().map(|a| (a.clone(), None)).collect();
            for g in cache.members.all() {
                who.extend(reached(&cache, &g.principal).into_iter().map(|p| (p, None)));
            }
            who.extend(registered);
            plan_named(&cache, who, next_row(&cache), &[])
        };
        self.make_personal(serial, making).await
    }

    /// ACCESS-79: each owner who holds less than admin on their own
    /// organization — the editor V2-41 gave, or nothing — given admin there
    /// by name, signed [`GrantedBy::Personal`], in one transaction. Their
    /// organizations; none when every owner is admin already, as at every
    /// start after the first of this build. As the store's [`System`]: the
    /// server's own upkeep, at its open, after [`Store::ensure_personal_orgs`].
    pub async fn ensure_owners_admin(&self, _sys: &System) -> Result<Vec<OrgId>, StoreError> {
        let serial = self.serial().await;
        let raising = raising(&self.tickets.read().expect("store lock poisoned"));
        if raising.is_empty() {
            return Ok(Vec::new());
        }
        let names: Vec<OrgId> = raising.iter().filter_map(|g| g.scope.org().cloned()).collect();
        let (stored, kept) = (raising.clone(), raising);
        self.write(
            serial,
            move |tx| Ok(stored.iter().try_for_each(|g| members::store(tx, g))?),
            move |cache, ()| kept.into_iter().for_each(|g| cache.members.put(g)),
            move |(), (), _| names,
        )
        .await
    }

    /// ACCESS-77: whether `principal` has an organization of their own. From the cache.
    pub fn has_own_org(&self, principal: &str) -> bool {
        self.tickets.read().expect("store lock poisoned").shortcodes.owns_one(principal)
    }

    /// ACCESS-77: `principal` given an organization of their own, at their
    /// sign-in, when they are a person and have none — named by the email
    /// kept of them, else by `email` (what this sign-in said), else as the
    /// service makes a name. As the store's own upkeep, at a verified
    /// sign-in (never a caller's write), as [`Store::name_own_org`] is. The
    /// organization made, or `None` (a key, or theirs is there already).
    pub async fn ensure_own_org(&self, principal: &str, email: Option<String>) -> Result<Option<OrgId>, StoreError> {
        if !is_person(principal) || self.has_own_org(principal) {
            return Ok(None);
        }
        let serial = self.serial().await;
        let making = {
            let cache = self.tickets.read().expect("store lock poisoned");
            plan_named(&cache, [(principal.to_string(), email)], next_row(&cache), &[])
        };
        Ok(self.make_personal(serial, making).await?.into_iter().next())
    }

    /// ACCESS-77: the identity provider's whole list of registered people
    /// put in place of the one before ([`Store::set_registered_accounts`]),
    /// then each of them given an organization of their own when they have
    /// none, named by the email they registered with. Registration grants
    /// nothing else. The organizations made.
    pub async fn keep_registered_accounts(&self, accounts: std::collections::BTreeMap<crate::vocab::Principal, RegisteredAccount>) -> Result<Vec<OrgId>, StoreError> {
        self.set_registered_accounts(accounts);
        let registered = self.registered_people();
        if registered.iter().all(|(p, _)| !is_person(p) || self.has_own_org(p)) {
            return Ok(Vec::new());
        }
        let serial = self.serial().await;
        let making = {
            let cache = self.tickets.read().expect("store lock poisoned");
            plan_named(&cache, registered, next_row(&cache), &[])
        };
        self.make_personal(serial, making).await
    }

    /// Each registered person, with the email they registered with — read
    /// before the cache, never under its lock.
    fn registered_people(&self) -> Vec<(String, Option<String>)> {
        self.registrations.read().expect("registration lock").iter().map(|(p, i)| (p.as_str().to_string(), i.identity.email.clone())).collect()
    }

    /// Keeps `making`, planned under `serial`: in one transaction, then the cache.
    async fn make_personal(&self, serial: tokio::sync::OwnedMutexGuard<()>, making: Vec<Making>) -> Result<Vec<OrgId>, StoreError> {
        if making.is_empty() {
            return Ok(Vec::new());
        }
        let names: Vec<OrgId> = making.iter().map(|m| m.org.clone()).collect();
        let kept = making.clone();
        self.write(serial, move |tx| Ok(keep(tx, &kept)?), move |cache, made| put(cache, making, made), move |_, (), _| names).await
    }
}
