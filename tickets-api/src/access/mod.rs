//! IDENTITY-19, IDENTITY-21, AUTH-7: **access** — what menger keeps beside
//! the protocol's gate.
//!
//! AUTH-7: the rule in front of every call is no longer menger's. With login
//! on, the service carries plexus-core's gate (AUTH-2): every call needs the
//! method's grant (`tickets.set_status`), held through a role on the scope
//! its target lives in, within the session's ceiling — default deny, decided
//! before a method runs. What menger supplies the gate lives here, over the
//! store ([`Book`]):
//!
//! - **roles** ([`plexus_rpc::core::plexus::Roles`] / `RoleStore`): each
//!   activation's declared `roles(...)` — `viewer` the reads, `editor` the
//!   reads and the writes; `admin`, built in, every grant — and an admin's
//!   edits (`auth.role_set`), kept in the store's `roles` table, which win;
//! - **memberships** (`Memberships` / `MembershipStore`): the members table
//!   (IDENTITY-21's rows keep their meaning: `viewer`, `editor`, `admin` on
//!   a shortcode or `*`) and the operator's `--admin` principals, admin on
//!   `*`;
//! - **scopes** (`Resolve`): a ticket lives in its shortcode, itself, its
//!   ancestors and the shortcodes hosting its shortcode — the filter
//!   language's `under`, read backwards ([`Store::scope_chain`]).
//!
//! What the gate does not do stays here, asked by each method as it starts
//! ([`Access::verify`]): a connection's session may have been signed out or
//! have expired since its upgrade (IDENTITY-19); someone signed in holding
//! nothing waits for an admin ([`Access::waiting`]); and a read without a
//! target — `list`, `search`, `watch` — answers only from where its grant is
//! held ([`VerifiedUser::scoped`]: the caller's filter AND `under` those
//! scopes, AND each ceiling layer's), as IDENTITY-21 and IDENTITY-37 made
//! it. Streams ask again at every event, as the grants stand then.
//!
//! ACCESS-9: what `verify` answers is a **capability** ([`user`]): a
//! [`VerifiedUser`], holding its [`Reach`] — its grants (direct ∪ its
//! teams'), compiled against the kept tree ([`reach`]), never as filter
//! text — from which a [`Permit`] for one ticket, or an [`AdminOf`] a
//! scope, is minted; [`Hidden`] when the ticket is not there or not its.
//! The store mints the one [`System`], for what acts for no user.
//!
//! ACCESS-24: **there is no open mode.** Every [`Access`] carries the gate
//! and a session table; a caller that proves no one reaches the anonymous
//! view and nothing else, and no [`VerifiedUser`] stands for "anyone".

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

use async_trait::async_trait;
use plexus_rpc::auth_core::identity::Principal;
use plexus_rpc::auth_core::RoleName;
use plexus_rpc::core::plexus::{
    AuthContext, Ceiling as GateCeiling, Gate, Grant as GateGrant, GrantSet, Membership, MembershipStore, Memberships,
    Resolve, RoleOrGrant, RoleStore, Roles, ScopeRef, StoreError as GateStoreError, ADMIN,
};

use crate::filter::Filter;
use crate::members::{Grant, Role, Scope, EVERYWHERE};
use crate::vocab::{GrantedBy, Grantee};
use crate::store::{Lens, Store};

pub mod reach;
pub mod user;
/// ACCESS-12: an open watch's caller, followed as the grants move.
pub mod following;
pub use following::{Closed, Followed, Following};
/// ACCESS-13: the frame's per-call request.
pub mod request;
/// ACCESS-73: the note someone who holds nothing leaves for the admins.
mod notes;
// ACCESS-77: an admin of `*` views the app as a member, read-only.
pub mod view_as;
pub use view_as::{is_view_as, view_as_refuses, view_as_until, view_id, VIEW_AS_COOKIE, VIEW_AS_KEY, VIEW_AS_SIGNED_IN, VIEW_AS_TTL_SECS, VIEW_ID_KEY};
pub use request::MengerRequest;
pub use crate::store::System;
pub use reach::{GrantsReach, Held, Reach, ReachKey};
pub use user::{Admin, AdminOf, Chatter, Deployer, DeployerOf, Editor, EditorOf, Forward, Hidden, On, Permit, ReadingAs, Refusal, RoleMark, VerifiedUser, Viewer};

/// The gate's reach for one call (plexus-core's): the grant a method was
/// admitted for, and where.
pub use plexus_rpc::core::plexus::Reach as GateReach;

/// The grantor named on `--admin` grants.
pub use crate::vocab::OPERATOR;

/// ACCESS-24: the operator a test acts as ([`Access::for_tests`],
/// [`Access::test_admin`]) — a well-formed key principal whose key no one
/// holds: a test verifies it in process, never over a socket.
#[cfg(any(test, feature = "test-support"))]
pub const TEST_ADMIN: &str = "key:7e57000000000000000000000000000000000000000000000000000000000001";

/// IDENTITY-35: `granted_by` of the grants the dev sign-in makes; AUTH-7:
/// of a grant made through `auth.grant`, which does not say who asked
/// ([`crate::vocab::GrantedBy`]).
pub use crate::vocab::{AUTH_GRANT, DEV_LOGIN};

/// IDENTITY-37: the most principals [`Access::waiting`] keeps — past it,
/// the one waiting longest is forgotten (it is listed again when it comes
/// back), so sign-ins without a grant cannot grow it without bound.
pub const WAITING_MAX: usize = 1000;

/// IDENTITY-42: the metadata key a minted session's ceiling rides under:
/// a list of layers, each a list of `role@SCOPE` (AUTH-7: or
/// `grant@SCOPE`); every layer must allow a check. The gate reads the same
/// key ([`plexus_rpc::core::plexus::CEILING_KEY`]).
pub const CEILING_KEY: &str = plexus_rpc::core::plexus::CEILING_KEY;

/// IDENTITY-42: the metadata key a key proof's agent id rides under.
pub const AGENT_KEY: &str = "agent";

/// IDENTITY-42: how long a minted session lasts unless asked, and at most.
pub const MINT_TTL_DEFAULT_SECS: u64 = 12 * 60 * 60;
pub const MINT_TTL_MAX_SECS: u64 = 24 * 60 * 60;

/// AUTH-7: a grant no method is and no role lists — only `admin` holds it
/// (admin holds every grant), so "is this caller admin on X" is the gate's
/// question for it on X, ceilings included. Moving a shortcode's root takes
/// it on both sides (IDENTITY-37), and `members.mine` says whether it is
/// held on `*`. `auth.role_set` cannot list it: it names no method.
pub const ADMINISTER: &str = "menger.administer";

/// AUTH-7: what menger calls "can see this ticket" outside a read of its
/// own — a write naming a blocker, a comment's ticket: where `tickets.get`
/// is held.
pub const SEES: &str = "tickets.get";

/// The metadata a minted session keeps from the identity that asked for it.
const KEPT_ON_MINT: &[&str] = &["principal", AGENT_KEY, "name", "username", "provider", "auth_method", "org_id", "tenant_id"];

/// ACCESS-69: what a caller's own sign-in says of how it signed in — the
/// provider's words, as the login put them in the session. `sign_in_method`
/// is how (`githuboauth`); `auth_method` is the token's kind and is not read.
/// The session's `auth_time` says when (0 for a session that names none), so
/// the latest sign-in is the one kept.
fn signed_in_as(ctx: &AuthContext) -> (crate::members::MemberIdentity, i64) {
    let said = |key: &str| ctx.get_metadata_string(key);
    let seen = crate::members::MemberIdentity { username: said("username"), email: said("email"), provider: said("provider"), method: said("sign_in_method") };
    (seen, ctx.metadata.get("auth_time").and_then(|v| v.as_i64()).unwrap_or(0))
}

/// Whether a session the server issued still stands.
pub trait SessionCheck: Send + Sync {
    fn alive(&self, key: &str) -> bool;
    /// SCAFFOLD-9: the metadata key a session-backed identity carries — the
    /// value [`SessionCheck::alive`] is asked about. The session table's own
    /// (menger's: plexus-login's `Sessions::session_key`), its one
    /// definition: this crate keeps no copy.
    fn key(&self) -> &str;
}

/// IDENTITY-42: the session table, as `session.login` and `session.logout`
/// reach it (menger's `sessions`).
pub trait SessionMint: Send + Sync {
    /// Starts a session for `ctx`, lasting `ttl_secs`: the token that opens
    /// it and when it ends. The token is kept only hashed; `ctx` is stamped
    /// with its session key ([`SessionCheck::key`]) and `expires_at`.
    /// FRAME-21: `Err` when the session could not be kept (its journal
    /// refused the row) — no token is handed out.
    fn mint(&self, ctx: AuthContext, ttl_secs: i64) -> Result<(String, i64), String>;
    /// Ends the session whose session key is `key`; whether it stood.
    fn end_key(&self, key: &str) -> bool;
}

/// A ceiling's scope — the vocabulary's rule (ACCESS-8 moved it there).
pub use crate::vocab::ceiling_scope_of;

/// ORG-4: the `under` name a held scope reads as — `*` none (everything);
/// an organization, `acme:`, itself (the filter's `under acme:`: every
/// ticket in it); a shortcode in one, `acme:MENGER.12`, its identity; a
/// ticket (a ceiling's) or a scope from before ORG-4, itself.
fn under_name(scope: &str) -> String {
    match scope.trim().split_once(':') {
        Some((org, "")) => format!("{}:", org.to_ascii_lowercase()),
        Some((_, id)) => id.to_ascii_uppercase(),
        None => scope.trim().to_ascii_uppercase(),
    }
}

/// CHAT-14: whether `scope` is in the organization `org`.
fn in_org(scope: &crate::members::Scope, org: &crate::address::OrgId, store: &Store) -> bool {
    match (scope, scope.org(), scope.ticket()) {
        (crate::members::Scope::Everywhere, ..) => true,
        (_, Some(o), _) => o == org,
        (_, None, Some(t)) => store.org_of(t.as_str()).as_ref() == Some(org),
        _ => false,
    }
}

/// Someone signed in with no grant yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub principal: String,
    pub name: Option<String>,
    pub provider: Option<String>,
    pub since: i64,
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// ===========================================================================
// The book: what the gate reads
// ===========================================================================

/// AUTH-7: menger's roles, memberships and scopes, over the store — the
/// three things the gate asks (and `auth.role_set`, `auth.grant`,
/// `auth.revoke` write). One value implements every trait; the service is
/// handed it once per trait. Answers from memory: the store's cache.
pub struct Book {
    store: OnceLock<Arc<Store>>,
    /// ACCESS-9: the store's [`System`], taken at [`Access::attach`] — what
    /// the access layer's own reads of the grants act as (ACCESS-10).
    system: OnceLock<Arc<System>>,
    admins: Vec<String>,
    /// UI-7: the server's own principal ([`Access::system_caller`]) — a
    /// `key:` whose subject is drawn at start from the OS's randomness, so
    /// no one holds a key that proves it; admin on `*` in memory, never a
    /// stored grant.
    service: String,
    /// Each role's grants as the activations declare them
    /// (`roles(...)`, merged by name) — seeded once the service is built
    /// ([`Book::seed`]).
    defaults: RwLock<BTreeMap<String, BTreeSet<String>>>,
    waiting: Mutex<WaitingList>,
}

/// The waiting list, and (ACCESS-29) its order by arrival beside it: at the
/// cap, the one waiting longest is found in O(log n), not by a scan.
#[derive(Default)]
struct WaitingList {
    by_principal: BTreeMap<String, Waiting>,
    by_since: BTreeSet<(i64, String)>,
}

impl WaitingList {
    fn remove(&mut self, principal: &str) {
        if let Some(w) = self.by_principal.remove(principal) {
            self.by_since.remove(&(w.since, w.principal));
        }
    }
}

/// UI-7: a `key:` principal no one can prove — 64 hex digits of the sha256
/// of two v4 UUIDs (the OS's randomness), drawn once per process.
fn service_principal() -> String {
    use sha2::{Digest, Sha256};
    let seed = format!("{}{}", uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
    let hex: String = Sha256::digest(seed.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    format!("key:{hex}")
}

impl Book {
    fn new(admins: Vec<String>) -> Self {
        Self { store: OnceLock::new(), system: OnceLock::new(), admins, service: service_principal(), defaults: RwLock::new(BTreeMap::new()), waiting: Mutex::new(WaitingList::default()) }
    }

    fn store(&self) -> Option<&Arc<Store>> {
        self.store.get()
    }

    /// ACCESS-11: the store and the [`System`] the access layer's own
    /// writes act as — `auth.grant`, `auth.revoke`, `auth.role_set` (the
    /// gate decided them), the operator's dev sign-in.
    fn writer(&self) -> Result<(&Arc<Store>, &System), GateStoreError> {
        match (self.store(), self.system.get()) {
            (Some(store), Some(system)) => Ok((store, &**system)),
            _ => Err(GateStoreError::new("no store is attached")),
        }
    }

    /// ACCESS-10: the stored grants of `principal`, read as the store's
    /// [`System`] (none before a store is attached with it).
    fn stored_grants(&self, principal: &str) -> Vec<Grant> {
        match (self.store(), self.system.get()) {
            (Some(store), Some(system)) => store.grants_of(&**system, principal),
            _ => Vec::new(),
        }
    }

    /// The declared roles (`DynamicHub::declared_roles`): what a role holds
    /// until an admin edits it.
    pub fn seed(&self, declared: BTreeMap<String, Vec<String>>) {
        let mut d = self.defaults.write().unwrap_or_else(|p| p.into_inner());
        for (role, grants) in declared {
            if role == ADMIN {
                continue;
            }
            d.entry(role).or_default().extend(grants);
        }
    }

    /// A principal's grants: its own ([`Book::own_grants_of`]) and,
    /// ACCESS-57, every grant to `everyone` — what each signed-in principal
    /// holds beside its own. Only ever asked for a principal: the anonymous
    /// caller names none, so it holds nothing of them (the gate asks
    /// [`Memberships::held`] only of a principal, and [`Access::verify_now`]
    /// refuses anyone else).
    pub fn grants_of(&self, principal: &str) -> Vec<Grant> {
        let mut grants = self.own_grants_of(principal);
        grants.extend(self.stored_grants(crate::vocab::EVERYONE));
        grants
    }

    /// ACCESS-57: a principal's own grants — the stored ones, ACCESS-9: its
    /// teams' (each a grant to `team:<name>`; the store says which teams it
    /// is in), and admin on `*` for an operator's `--admin` — and not
    /// `everyone`'s: holding none of these, a principal is waiting for an
    /// admin, whatever `everyone` lets it read meanwhile.
    pub fn own_grants_of(&self, principal: &str) -> Vec<Grant> {
        let mut grants = self.stored_grants(principal);
        if let Some(store) = self.store() {
            for team in store.teams_of(principal) {
                grants.extend(self.stored_grants(&crate::vocab::Grantee::Team(team).to_string()));
            }
        }
        if self.admins.iter().any(|a| a == principal) || principal == self.service {
            // ACCESS-48: an operator's `--admin` is a principal (the command
            // line refuses one that is not), so it is one here.
            if let Ok(p) = principal.parse::<crate::vocab::Grantee>() {
                grants.push(Grant { principal: p, scope: Scope::Everywhere, role: Role::Admin, granted_by: GrantedBy::Operator, at: 0 });
            }
        }
        grants
    }

    /// ACCESS-77: whether `principal` has been accepted — holds a grant of
    /// its own ([`Book::own_grants_of`]) other than the admin (ACCESS-79) on its own
    /// organization ([`GrantedBy::Personal`]), which a person is given at
    /// registration or sign-in and which leaves them waiting for an admin.
    fn accepted(&self, principal: &str) -> bool {
        self.own_grants_of(principal).iter().any(|g| g.granted_by != GrantedBy::Personal)
    }

    fn granted(&self, principal: &str) {
        self.waiting.lock().unwrap().remove(principal);
        // ACCESS-73: and the note they left for the admins goes.
        if let Some(store) = self.store() {
            store.forget_waiting_note(principal);
        }
    }

    /// Puts `principal` on the waiting list, unless it is there (IDENTITY-37:
    /// bounded — the one waiting longest goes).
    fn wait(&self, principal: &str, name: Option<String>, provider: Option<String>) -> Waiting {
        let mut waiting = self.waiting.lock().unwrap();
        if let Some(w) = waiting.by_principal.get(principal) {
            return w.clone();
        }
        while waiting.by_principal.len() >= WAITING_MAX {
            let Some((_, oldest)) = waiting.by_since.pop_first() else { break };
            waiting.by_principal.remove(&oldest);
        }
        let w = Waiting { principal: principal.to_string(), name, provider, since: now() };
        waiting.by_since.insert((w.since, w.principal.clone()));
        waiting.by_principal.insert(principal.to_string(), w.clone());
        w
    }
}

impl Roles for Book {
    fn grants(&self, role: &RoleName) -> Option<GrantSet> {
        if role.as_str() == ADMIN {
            return Some(GrantSet::All);
        }
        if let Some(edited) = self.store().and_then(|s| s.role_edits().remove(role.as_str())) {
            return Some(GrantSet::listed(edited));
        }
        let d = self.defaults.read().unwrap_or_else(|p| p.into_inner());
        d.get(role.as_str()).map(|g| GrantSet::listed(g.iter().cloned()))
    }

    fn names(&self) -> Vec<RoleName> {
        let mut names: BTreeSet<String> = self.defaults.read().unwrap_or_else(|p| p.into_inner()).keys().cloned().collect();
        if let Some(s) = self.store() {
            names.extend(s.role_edits().into_keys());
        }
        names.insert(ADMIN.to_string());
        names.into_iter().map(RoleName::new).collect()
    }
}

#[async_trait]
impl RoleStore for Book {
    async fn set(&self, role: &RoleName, grants: GrantSet) -> Result<(), GateStoreError> {
        let GrantSet::Listed(set) = grants else {
            return Err(GateStoreError::new("only admin holds every grant"));
        };
        let (store, system) = self.writer()?;
        let grants: Vec<String> = set.iter().map(|g| g.as_str().to_string()).collect();
        store.set_role(system, role.as_str().to_string(), grants).await.map_err(|e| GateStoreError::new(e.to_string()))
    }
}

impl Memberships for Book {
    fn held(&self, who: &Principal) -> Vec<Membership> {
        memberships(who, self.grants_of(&who.to_string()))
    }

    /// ACCESS-58: without `everyone`'s, so `auth.waiting` and `auth.signup`
    /// decide waiting as `members.requests` does. ACCESS-77: and without
    /// the editor on their own organization, which is not acceptance.
    fn own_held(&self, who: &Principal) -> Vec<Membership> {
        let mut own = self.own_grants_of(&who.to_string());
        own.retain(|g| g.granted_by != GrantedBy::Personal);
        memberships(who, own)
    }
}

fn memberships(who: &Principal, grants: Vec<Grant>) -> Vec<Membership> {
    grants
        .into_iter()
        .map(|g| Membership { principal: who.clone(), role: RoleName::new(g.role.as_str()), scope: ScopeRef::parse(&g.scope.text()) })
        .collect()
}

#[async_trait]
impl MembershipStore for Book {
    async fn grant(&self, m: Membership) -> Result<(), GateStoreError> {
        let (store, system) = self.writer()?;
        // IDENTITY-21's rows hold viewer, editor or admin (DEPLOY-14: or
        // deployer); a role an admin defined with auth.role_set is not a
        // membership menger keeps yet.
        let role: Role = m.role.as_str().parse().map_err(|_| {
            GateStoreError::new(format!("unknown Menger membership role {}", m.role))
        })?;
        // ORG-4: kept as the store keeps a scope — the org, the identity.
        let scope = store.scope_named(m.scope.as_str()).map_err(|e| GateStoreError::new(e.to_string()))?;
        let principal = crate::vocab::Principal::from(&m.principal);
        let g = Grant { principal: Grantee::Principal(principal.clone()), scope, role, granted_by: GrantedBy::AuthGrant, at: now() };
        store.grant(system, g).await.map_err(|e| GateStoreError::new(e.to_string()))?;
        self.granted(principal.as_str());
        Ok(())
    }

    async fn revoke(&self, principal: &Principal, role: Option<&RoleName>, scope: &ScopeRef) -> Result<Vec<RoleName>, GateStoreError> {
        let (store, system) = self.writer()?;
        let scope = store.scope_named(scope.as_str()).map_err(|e| GateStoreError::new(e.to_string()))?;
        let who = principal.to_string();
        let held = self.stored_grants(&who).into_iter().find(|g| g.scope == scope);
        let Some(held) = held.filter(|g| role.is_none_or(|r| r.as_str() == g.role.as_str())) else {
            return Ok(Vec::new());
        };
        store.revoke(system, held.principal.clone(), scope).await.map_err(|e| GateStoreError::new(e.to_string()))?;
        Ok(vec![RoleName::new(held.role.as_str())])
    }
}

impl Resolve for Book {
    fn chain(&self, target: &str) -> Option<Vec<ScopeRef>> {
        if target.trim() == EVERYWHERE {
            return Some(vec![ScopeRef::Everywhere]);
        }
        let store = self.store()?;
        // A target no scope could hold (`a b`) lives only in `*`: an admin
        // of `*` reaches the method, which says what is wrong with it.
        // ORG-4: each shortcode as `org:ID`, then the organization, `org:`.
        let mut out: Vec<ScopeRef> = store.gate_chain(target).unwrap_or_default().into_iter().map(ScopeRef::Named).collect();
        out.push(ScopeRef::Everywhere);
        Some(out)
    }
}

// ===========================================================================
// Access
// ===========================================================================

/// The rule's state. Cheap to clone: one per activation, all sharing it.
#[derive(Clone)]
pub struct Access {
    sessions: Arc<dyn SessionCheck>,
    minter: Option<Arc<dyn SessionMint>>,
    book: Arc<Book>,
    gate: Gate,
    /// ACCESS-12: moved by every sign-out through this access layer — what
    /// wakes an open watch to verify its caller again.
    ended: Arc<tokio::sync::watch::Sender<u64>>,
    /// V2-31: the quota service's meter, once the builder attaches it — what
    /// a write reserves its bytes and count against; every reserve allowed
    /// until then (a test's).
    meter: menger_quota::MeterSlot,
    /// ACCESS-77: whether this menger's socket takes a view-as tab's cookie
    /// (`session.view_as`): with login on, it does; the build without login,
    /// whose every tab is the local admin, opens no view.
    views_as: bool,
}

impl Access {
    /// The rule: the service carries the gate over this rule's [`Book`],
    /// sessions are checked on every call, and `admins` hold admin on `*`
    /// from the operator; an anonymous caller reaches only the door.
    /// ACCESS-24: the only one there is — login is always on.
    pub fn with_login(sessions: Arc<dyn SessionCheck>, admins: Vec<String>) -> Self {
        let book = Arc::new(Book::new(admins));
        let gate = Gate::new(book.clone(), book.clone(), book.clone());
        Self { sessions, minter: None, book, gate, ended: Arc::new(tokio::sync::watch::channel(0).0), meter: menger_quota::MeterSlot::default(), views_as: true }
    }

    /// ACCESS-10: for a test in another module (compiled out of the
    /// server): no session to end, and the roles as the activations declare
    /// a part of them — `viewer` the reads (`tickets.get`, `tickets.list`),
    /// `editor` those and `tickets.set_status`. ACCESS-24: its one operator
    /// is [`TEST_ADMIN`] (admin on `*`; [`Access::test_admin`] verifies it),
    /// what a test that once ran with login off acts as.
    #[cfg(any(test, feature = "test-support"))]
    pub fn for_tests() -> Self {
        struct Never;
        impl SessionCheck for Never {
            fn alive(&self, _: &str) -> bool {
                false
            }
            fn key(&self) -> &str {
                "menger_session"
            }
        }
        let a = Self::with_login(Arc::new(Never), vec![TEST_ADMIN.to_string()]);
        let viewer = vec!["tickets.get".to_string(), "tickets.list".to_string()];
        let mut editor = viewer.clone();
        editor.push("tickets.set_status".into());
        a.book().seed(BTreeMap::from([("viewer".to_string(), viewer), ("editor".to_string(), editor)]));
        a
    }

    /// ACCESS-24: [`TEST_ADMIN`], verified by this rule — an operator's
    /// `--admin`, admin on `*` (a test's; any [`Access`] naming it).
    #[cfg(any(test, feature = "test-support"))]
    pub fn test_admin(&self) -> VerifiedUser {
        let ctx = AuthContext::new(TEST_ADMIN.into(), "test".into(), vec![], serde_json::json!({ "principal": TEST_ADMIN, AGENT_KEY: "test" }));
        self.verify_now(&ctx).expect("the test admin is an --admin of this rule")
    }

    /// IDENTITY-42: `session.login` / `auth.login {session}` and the logouts
    /// mint and end sessions in `minter` (menger's session table).
    pub fn minting(mut self, minter: Arc<dyn SessionMint>) -> Self {
        self.minter = Some(minter);
        self
    }

    /// SCAFFOLD-9: the metadata key a session-backed identity carries — the
    /// session table's ([`SessionCheck::key`]).
    pub fn session_key(&self) -> &str {
        self.sessions.key()
    }

    /// The store whose members and roles decide (the builder attaches it).
    /// ACCESS-9: the access layer takes the store's [`System`] here, when
    /// no one has taken it before.
    pub fn attach(&self, store: Arc<Store>) {
        if let Some(system) = store.system() {
            let _ = self.book.system.set(Arc::new(system));
        }
        let _ = self.book.store.set(store);
    }

    /// ACCESS-10: [`Access::attach`], handed the store's [`System`] by
    /// whoever took it at the open (the builder, which read the store as
    /// the system first).
    /// ACCESS-11: shared — the builder keeps the store's upkeep (the purge)
    /// acting as it too.
    pub fn attach_with(&self, store: Arc<Store>, system: impl Into<Arc<System>>) {
        let _ = self.book.system.set(system.into());
        let _ = self.book.store.set(store);
    }

    /// CHAT-3: whether `principal` — named by a caller, not the caller —
    /// can read the ticket `key` by its grants (a viewer's role, or more,
    /// on a scope covering it).
    pub fn reads_ticket(&self, principal: &str, key: &str, store: &Store) -> bool {
        let Some(chain) = store.gate_chain(key) else { return false };
        Reach::of_grants(&self.book, &self.gate, principal).covers::<Viewer>(key, &chain)
    }

    /// COMP-16: `principal`'s reach by its grants alone (direct, its
    /// teams', the operator's; no session, so no ceiling) — a body's author,
    /// as a [`crate::store::Reader`] reading where it holds `tickets.get`
    /// ([`SEES`]): what bounds the frame of a body it wrote. Never a
    /// caller's own reach.
    pub fn grants_reach(&self, principal: &str) -> GrantsReach {
        GrantsReach { principal: principal.to_string(), reach: Reach::of_grants(&self.book, &self.gate, principal) }
    }

    /// CHAT-14: whether `principal` holds a grant in the organization `org`
    /// — on `*`, on the org or a shortcode in it, on a ticket or a subtree
    /// there (a team's grant by each of its members; the operator's
    /// `--admin`s): who may be in a chat outside tickets there.
    pub fn member_of(&self, principal: &str, org: &crate::address::OrgId, store: &Store) -> bool {
        self.book.grants_of(principal).iter().any(|g| in_org(&g.scope, org, store))
    }

    /// CHAT-14: every principal holding a grant in `org` (`None`: in any) —
    /// each team's members by name, the operator's `--admin`s.
    pub fn members_in(&self, org: Option<&crate::address::OrgId>, store: &Store) -> std::collections::BTreeSet<String> {
        let mut grants = self.stored();
        for admin in self.admins() {
            grants.extend(self.grants_of(&admin));
        }
        let mut who = std::collections::BTreeSet::new();
        for g in grants.into_iter().filter(|g| org.is_none_or(|o| in_org(&g.scope, o, store))) {
            match g.principal {
                crate::vocab::Grantee::Principal(p) => {
                    who.insert(p.to_string());
                }
                crate::vocab::Grantee::Team(t) => who.extend(self.team(&t).into_iter().flat_map(|(_, members, _)| members).map(|m| m.principal.to_string())),
                // ACCESS-57: everyone names no one to offer.
                crate::vocab::Grantee::Everyone => {}
            }
        }
        who
    }

    /// AUTH-7: the roles, memberships and scopes the gate reads.
    pub fn book(&self) -> Arc<Book> {
        self.book.clone()
    }

    /// AUTH-7: a gate over the same book as the service's — the same answers,
    /// for the questions a method asks itself.
    pub fn gate(&self) -> &Gate {
        &self.gate
    }

    /// A principal's grants: the stored ones, its teams', admin on `*` for
    /// an operator's `--admin`, and (ACCESS-57) `everyone`'s.
    pub fn grants_of(&self, principal: &str) -> Vec<Grant> {
        self.book.grants_of(principal)
    }

    /// ACCESS-57: a principal's grants without `everyone`'s — what decides
    /// whether it waits for an admin.
    pub fn own_grants_of(&self, principal: &str) -> Vec<Grant> {
        self.book.own_grants_of(principal)
    }

    /// ACCESS-10: every stored grant, by principal then scope — read as the
    /// store's [`System`] (`members.list` cuts it to where its caller is
    /// admin).
    pub fn stored(&self) -> Vec<Grant> {
        match (self.book.store(), self.book.system.get()) {
            (Some(store), Some(system)) => store.grants(system),
            _ => Vec::new(),
        }
    }

    /// ACCESS-22: every team, by name — in `orgs` when given — read as the
    /// store's [`System`] (none before a store is attached).
    pub fn teams(&self, orgs: Option<&[crate::address::OrgId]>) -> Vec<crate::members::Team> {
        match (self.book.store(), self.book.system.get()) {
            (Some(store), Some(system)) => store.teams(system, orgs),
            _ => Vec::new(),
        }
    }

    /// ACCESS-22: the team `name`, its members and its grants, read as the
    /// store's [`System`].
    pub fn team(&self, name: &crate::vocab::TeamName) -> Option<(crate::members::Team, Vec<crate::members::TeamMember>, Vec<Grant>)> {
        match (self.book.store(), self.book.system.get()) {
            (Some(store), Some(system)) => store.team(system, name),
            _ => None,
        }
    }

    /// ACCESS-22: the teams `principal` is in, each as it stands.
    pub fn teams_of(&self, principal: &str) -> Vec<crate::members::Team> {
        let Some(store) = self.book.store() else { return Vec::new() };
        store.teams_of(principal).iter().filter_map(|t| self.team(t).map(|(team, _, _)| team)).collect()
    }

    /// UI-7: the server's own caller — what one service calls another as
    /// through the seam when the answer must not depend on who asked (the
    /// ui service reading `tickets`' schema): admin on `*`, held in memory
    /// by a principal no key proves ([`Book`]'s `service`), never stored.
    pub fn system_caller(&self) -> AuthContext {
        let p = self.book.service.clone();
        AuthContext::new(p.clone(), "system".into(), vec![], serde_json::json!({ "principal": p, "name": "menger" }))
    }

    /// V2-31: the quota service's meter — empty (every reserve allowed)
    /// until the builder attaches the seam ([`menger_quota::MeterSlot::attach`]).
    pub fn meter(&self) -> &menger_quota::MeterSlot {
        &self.meter
    }

    /// The operator's `--admin` principals.
    pub fn admins(&self) -> Vec<String> {
        self.book.admins.clone()
    }

    /// IDENTITY-35: a grant the operator's dev sign-in makes (test only),
    /// kept in the store like any other and signed `granted_by` `dev-login`.
    pub async fn dev_grant(&self, principal: &str, scope: &str, role: Role) -> Result<Grant, String> {
        let (store, system) = self.book.writer().map_err(|e| e.to_string())?;
        let scope = store.scope_named(scope).map_err(|e| e.to_string())?;
        let who = principal.parse::<crate::vocab::Grantee>()?;
        let g = Grant { principal: who, scope, role, granted_by: GrantedBy::DevLogin, at: now() };
        let g = store.grant(system, g).await.map_err(|e| e.to_string())?;
        self.granted(principal);
        Ok(g)
    }

    /// IDENTITY-35: a roster user's grants made exactly `grants`: each kept,
    /// and every other stored grant of theirs revoked.
    pub async fn dev_set_grants(&self, principal: &str, grants: &[(Role, String)]) -> Result<(), String> {
        let (store, system) = self.book.writer().map_err(|e| e.to_string())?;
        let named: Vec<Scope> = grants.iter().map(|(_, s)| store.scope_named(s).map_err(|e| e.to_string())).collect::<Result<_, _>>()?;
        for g in self.book.stored_grants(principal) {
            // V2-41: a person's editor in their own organization stays.
            if !named.contains(&g.scope) && g.granted_by != crate::vocab::GrantedBy::Personal {
                store.revoke(system, g.principal, g.scope).await.map_err(|e| e.to_string())?;
            }
        }
        for (role, scope) in grants {
            self.dev_grant(principal, scope, *role).await?;
        }
        Ok(())
    }

    /// A grant was made: its principal waits no longer.
    pub fn granted(&self, principal: &str) {
        self.book.granted(principal);
    }

    /// Everyone signed in who holds no grant yet, by when they first came.
    pub fn waiting(&self) -> Vec<Waiting> {
        let mut w: Vec<Waiting> = self.book.waiting.lock().unwrap().by_principal.values().cloned().collect();
        w.sort_by_key(|w| w.since);
        w
    }

    /// AUTH-7, `auth.signup` by someone signed in holding nothing: on the
    /// waiting list (asking again keeps the first `since`).
    pub fn ask_access(&self, ctx: &AuthContext) -> Result<Waiting, String> {
        let principal = ctx.principal().map(|p| p.to_string()).ok_or("sign in first")?;
        Ok(self.book.wait(&principal, ctx.get_metadata_string("name"), ctx.get_metadata_string("provider")))
    }

    /// AUTH-7: a connection opened as `ctx` (at the upgrade): holding
    /// nothing, it waits for an admin ([`Access::waiting`]). ACCESS-9: an
    /// identity naming no principal is no one to wait.
    pub fn notice(&self, ctx: &AuthContext) {
        if !ctx.is_authenticated() {
            return;
        }
        let Some(principal) = ctx.principal().map(|p| p.to_string()) else { return };
        self.own_org_behind(&principal, ctx);
        if !self.book.accepted(&principal) {
            self.book.wait(&principal, ctx.get_metadata_string("name"), ctx.get_metadata_string("provider"));
        }
    }

    /// ACCESS-77: a person signing in given their own organization, behind
    /// the upgrade, which does not wait — when they have none
    /// ([`Access::own_org_at_sign_in`]).
    fn own_org_behind(&self, principal: &str, ctx: &AuthContext) {
        let Some(store) = self.book.store() else { return };
        if !crate::store::is_person(principal) || store.has_own_org(principal) {
            return;
        }
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let (access, ctx) = (self.clone(), ctx.clone());
            runtime.spawn(async move { access.own_org_at_sign_in(&ctx).await });
        }
    }

    /// ACCESS-77: the person `ctx` signs in as given their own organization
    /// when they have none, named by the email the sign-in carries — the
    /// store's upkeep ([`Store::ensure_own_org`]). It is not acceptance:
    /// holding only it, they still wait. The organization made, if one was.
    pub async fn own_org_at_sign_in(&self, ctx: &AuthContext) -> Option<crate::address::OrgId> {
        let principal = ctx.principal()?.to_string();
        let store = self.book.store()?;
        match store.ensure_own_org(&principal, ctx.get_metadata_string("email")).await {
            Ok(made) => made,
            Err(e) => {
                tracing::warn!("ACCESS-77: an own organization could not be made at a sign-in: {e}");
                None
            }
        }
    }

    /// Whether a signed-in identity's sign-in still stands: not expired, its
    /// session not signed out. `Err`: why not.
    pub fn alive(&self, ctx: &AuthContext) -> Result<(), String> {
        self.liveness(ctx).map_err(String::from)
    }

    fn liveness(&self, ctx: &AuthContext) -> Result<(), Refusal> {
        if let Some(exp) = ctx.metadata.get("expires_at").and_then(|v| v.as_i64()) {
            if exp <= now() {
                return Err(Refusal::Expired);
            }
        }
        if let Some(key) = ctx.get_metadata_string(self.sessions.key()) {
            if !self.sessions.alive(&key) {
                return Err(Refusal::SignedOut);
            }
        }
        Ok(())
    }

    /// ACCESS-9: the one door to a [`VerifiedUser`]. What the gate does not
    /// ask, asked here (it has admitted the call already): the identity is
    /// signed in, its sign-in alive and unexpired, its principal parsed by
    /// the identity layer (`vocab::Principal`'s grammar; never its
    /// `user_id` instead), its ceiling readable; its grants resolved —
    /// direct ∪ its teams' ∪ the operator's ∪ (ACCESS-57) `everyone`'s — at
    /// the grants generation of now. A signed-in user holding nothing of
    /// its own joins the waiting list (and
    /// is still verified: a read then says it holds nothing). ACCESS-24:
    /// never anyone — an identity that proves no one is refused.
    /// Synchronous: it reads the cache and nothing else, so a method
    /// verifies before its stream starts.
    pub fn verify_now(&self, ctx: &AuthContext) -> Result<VerifiedUser, Refusal> {
        if !ctx.is_authenticated() {
            return Err(Refusal::SignIn);
        }
        self.liveness(ctx)?;
        let p = ctx.principal().ok_or(Refusal::NoPrincipal)?;
        let principal: crate::vocab::Principal = p.to_string().parse().map_err(|_| Refusal::NoPrincipal)?;
        let reach = Reach::resolve(&self.book, &self.gate, principal.as_str(), ctx)?;
        let name = ctx.get_metadata_string("name");
        // ACCESS-77: a view as a member notices nothing of theirs.
        if !is_view_as(ctx) {
            self.notice_verified(principal.as_str(), name.as_deref(), ctx);
        }
        Ok(VerifiedUser::verified(principal, name, reach, ctx.clone()))
    }

    /// A signed-in user verified: one holding nothing of its own joins the
    /// waiting list; one holding a grant is noticed, its name and (ACCESS-69)
    /// how it signed in kept for the permissions page.
    fn notice_verified(&self, principal: &str, name: Option<&str>, ctx: &AuthContext) {
        if !self.book.accepted(principal) {
            // ACCESS-77: one waiting has their own organization, however they reached here.
            self.own_org_behind(principal, ctx);
            self.book.wait(principal, name.map(str::to_string), ctx.get_metadata_string("provider"));
            return;
        }
        self.book.granted(principal);
        if let Some(store) = self.book.store() {
            if let Some(name) = name {
                store.observe_member_name(principal, name);
            }
            // ACCESS-69: and how it signed in, for the permissions page.
            store.observe_member_identity(principal, || signed_in_as(ctx));
        }
    }

    /// [`Access::verify`] for a method's call: `auth` as the method got it
    /// (none, or anonymous, is refused with login on), and the grant the
    /// gate admitted it for (`reach`), which the user's reads answer under.
    /// Its refusal in words, as an in-band error says it.
    pub fn verify_call(&self, auth: Option<&AuthContext>, reach: &GateReach) -> Result<VerifiedUser, String> {
        let ctx = auth.filter(|c| c.is_authenticated()).ok_or(Refusal::SignIn)?;
        Ok(self.verify_now(ctx)?.for_call(reach.grant().cloned()))
    }

    /// ACCESS-13: **the frame's resolver** — every method of an activation
    /// on the frame takes `#[from_auth(self.access.verify)] user:
    /// VerifiedUser`, so the dispatch runs this before the method's body
    /// (and before its parameters are read: auth before params, ACCESS-6).
    /// [`Access::verify_now`] for the call being dispatched: the identity the
    /// upgrade proved, the grant the gate admitted the call for
    /// ([`plexus_rpc::core::plexus::current_reach`], read here, in the dispatch's
    /// scope) — kept on the user, with that reach, so an open watch can ask
    /// the gate again as the grants move ([`Following::of`]). Its refusal is
    /// typed on the wire (MACRO-14): a sign-in that does not stand is
    /// `unauthenticated` (-32001), anything else `forbidden` (-32003).
    pub async fn verify(&self, ctx: &AuthContext) -> Result<VerifiedUser, plexus_rpc::core::plexus::PlexusError> {
        // plexus-core 0.9 (RETURNS-47): fails closed outside a call —
        // never a reach of everywhere by default.
        self.verify_in(ctx, plexus_rpc::core::plexus::current_reach()?)
    }

    /// [`Access::verify`] with the call's reach given: what the frame's
    /// resolver answers once the dispatch has read it.
    pub fn verify_in(&self, ctx: &AuthContext, reach: GateReach) -> Result<VerifiedUser, plexus_rpc::core::plexus::PlexusError> {
        let user = self.verify_now(ctx).map_err(plexus_rpc::core::plexus::PlexusError::from)?;
        Ok(user.for_call(reach.grant().cloned()).following(reach))
    }

    /// LCLIENT-10: [`Access::verify`] for a method bound to an organization
    /// (`#[from_auth(self.access.verify_on_an_org)]`): the gate admitted the
    /// call wherever its grant is held; this holds it to `*` or an
    /// organization itself ([`VerifiedUser::on_an_org`]), and its refusal is
    /// the gate's own, typed, before the method's parameters are read.
    pub async fn verify_on_an_org(&self, ctx: &AuthContext) -> Result<VerifiedUser, plexus_rpc::core::plexus::PlexusError> {
        let user = self.verify(ctx).await?;
        user.on_an_org()?;
        Ok(user)
    }

    /// The grants generation now ([`Store::grants_generation`]) — `0`
    /// before a store is attached.
    pub fn generation(&self) -> u64 {
        self.book.store().map(|s| s.grants_generation()).unwrap_or(0)
    }

    /// One `role@SCOPE` or `grant@SCOPE` ceiling entry, as a minted session
    /// keeps it: the role one this menger knows (or a dotted grant), the
    /// scope `*`, a shortcode or a ticket, upper case.
    pub fn ceiling_entry(&self, text: &str) -> Result<String, String> {
        let (left, scope) = text
            .trim()
            .split_once('@')
            .ok_or_else(|| format!("`{}` is not role@SCOPE (e.g. editor@IDENTITY, viewer@*)", text.trim()))?;
        let left = left.trim();
        let scope = ceiling_scope_of(scope)?;
        // ORG-4: a shortcode or an organization as the store keeps it, so
        // the gate's chain holds it (a ticket stays its key-like spelling).
        // ORG-9: a key splits at its last hyphen (`SYNAPSE-CC-1`).
        let ticket = crate::address::split_key(&scope).is_some();
        let scope = match self.book.store() {
            Some(store) if !ticket => store.scope_named(&scope).map_err(|e| e.to_string())?.text(),
            // ACCESS-21: a ticket in a ceiling is it and its subtree, as
            // IDENTITY-42 made it — kept `under` its key, which the gate's
            // chain holds for it and every ticket below it (its key bare is
            // the ticket alone).
            _ if ticket => format!("{}{scope}", crate::members::UNDER),
            _ => scope,
        };
        if left.contains('.') {
            let ok = left.split_once('.').is_some_and(|(a, m)| {
                let word = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                word(a) && word(m)
            });
            if !ok {
                return Err(format!("`{left}` is not a grant (e.g. tickets.get)"));
            }
            return Ok(format!("{left}@{scope}"));
        }
        let role = left.to_ascii_lowercase();
        if !self.book.names().iter().any(|r| r.as_str() == role) {
            let known: Vec<String> = self.book.names().iter().map(|r| r.as_str().to_string()).collect();
            return Err(format!("unknown role `{left}` — the roles are {}", known.join(", ")));
        }
        Ok(format!("{role}@{scope}"))
    }

    /// IDENTITY-42, `session.login` (AUTH-7: and `auth.login {session}`): a
    /// session for the caller, lasting `ttl_secs` (default 12 h, at most
    /// 24 h), held to `scope` when given — and to any ceiling the caller's
    /// own session holds, so it is never wider. Any signed-in caller may
    /// mint one; it acts as the caller's principal, agent, name and
    /// provider.
    pub fn mint(&self, auth: Option<&AuthContext>, ttl_secs: Option<u64>, scope: Option<Vec<String>>) -> Result<Minted, String> {
        let Some(minter) = self.minter.as_ref() else {
            return Err("this menger mints no sessions: there is no session to log in".into());
        };
        let Some(ctx) = auth.filter(|c| c.is_authenticated()) else {
            return Err("sign in first: only a signed-in caller can log in a session".into());
        };
        self.alive(ctx)?;
        // ACCESS-77: a view as a member is half an hour, and mints no longer one.
        if is_view_as(ctx) {
            return Err("a view as a member mints no session".into());
        }
        let layers: Vec<Vec<String>> = GateCeiling::layers_of(ctx).map_err(|e| e.to_string())?.iter().map(|l| l.text()).collect();
        let principal = ctx.principal().map(|p| p.to_string()).ok_or_else(|| Refusal::NoPrincipal.to_string())?;
        let ttl = ttl_secs.unwrap_or(MINT_TTL_DEFAULT_SECS);
        if ttl == 0 || ttl > MINT_TTL_MAX_SECS {
            return Err(format!("ttl_secs is 1 to {MINT_TTL_MAX_SECS} (24 h); default {MINT_TTL_DEFAULT_SECS} (12 h)"));
        }
        let asked: Option<Vec<String>> = match scope {
            None => None,
            Some(entries) => {
                let entries: Vec<String> = entries.iter().map(|e| e.trim().to_string()).filter(|e| !e.is_empty()).collect();
                if entries.is_empty() {
                    return Err("a scope names at least one role@SCOPE (e.g. editor@IDENTITY)".into());
                }
                Some(entries.iter().map(|e| self.ceiling_entry(e)).collect::<Result<_, _>>()?)
            }
        };
        let mut ceiling = layers.clone();
        ceiling.extend(asked.clone());
        let shown = asked.or_else(|| layers.last().cloned()).unwrap_or_default();

        let mut meta = serde_json::Map::new();
        for key in KEPT_ON_MINT {
            if let Some(v) = ctx.metadata.get(*key) {
                meta.insert((*key).to_string(), v.clone());
            }
        }
        meta.insert("principal".into(), principal.clone().into());
        if !ceiling.is_empty() {
            let layers: Vec<serde_json::Value> = ceiling.iter().map(|c| c.clone().into()).collect();
            meta.insert(CEILING_KEY.into(), layers.into());
        }
        let agent = ctx.get_metadata_string(AGENT_KEY);
        let name = ctx.get_metadata_string("name");
        // A session id that says what it is (the session's key rides in the
        // metadata): an empty one would read as no one.
        let minted = AuthContext::new(ctx.user_id.clone(), "mgs".into(), ctx.roles.clone(), serde_json::Value::Object(meta));
        let (token, expires_at) = minter.mint(minted, ttl as i64)?;
        Ok(Minted { token, principal, agent, name, expires_at, scope: shown })
    }

    /// AUTH-7: a session for an identity a browser sign-in proved (the
    /// loopback flow's code): no ceiling, `ttl_secs` long. Its metadata is
    /// the sign-in's, its session key and expiry the new session's own.
    pub fn mint_for(&self, ctx: AuthContext, ttl_secs: u64) -> Result<Minted, String> {
        let Some(minter) = self.minter.as_ref() else {
            return Err("this menger mints no sessions: there is no session to log in".into());
        };
        let principal = ctx.principal().map(|p| p.to_string()).ok_or_else(|| Refusal::NoPrincipal.to_string())?;
        let mut meta = serde_json::Map::new();
        if let Some(obj) = ctx.metadata.as_object() {
            for (k, v) in obj {
                if k != self.session_key() && k != "expires_at" && k != CEILING_KEY {
                    meta.insert(k.clone(), v.clone());
                }
            }
        }
        meta.insert("principal".into(), principal.clone().into());
        let agent = ctx.get_metadata_string(AGENT_KEY);
        let name = ctx.get_metadata_string("name");
        let minted = AuthContext::new(ctx.user_id.clone(), "mgs".into(), ctx.roles.clone(), serde_json::Value::Object(meta));
        let (token, expires_at) = minter.mint(minted, ttl_secs.clamp(1, MINT_TTL_MAX_SECS) as i64)?;
        Ok(Minted { token, principal, agent, name, expires_at, scope: Vec::new() })
    }

    /// IDENTITY-42, `session.logout`: ends the session the caller's
    /// connection is on. A connection a credential opened directly (a key
    /// proof, a provider's token) holds no session to end.
    pub fn logout(&self, auth: Option<&AuthContext>) -> Result<(), String> {
        let Some(minter) = self.minter.as_ref() else {
            return Err("this menger mints no sessions: there is no session to log out".into());
        };
        match auth.filter(|c| c.is_authenticated()).and_then(|c| c.get_metadata_string(self.session_key())) {
            Some(key) => {
                minter.end_key(&key);
                // ACCESS-12: the open watches look again.
                self.ended.send_modify(|n| *n += 1);
                Ok(())
            }
            None => Err("this connection holds no session to log out (session.login mints one)".into()),
        }
    }
}

/// IDENTITY-42: what `session.login` minted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Minted {
    pub token: String,
    pub principal: String,
    pub agent: Option<String>,
    pub name: Option<String>,
    pub expires_at: i64,
    pub scope: Vec<String>,
}

#[cfg(test)]
mod tests;

