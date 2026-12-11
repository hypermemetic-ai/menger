//! ORG-4: the `orgs` activation — **the one declaration**, as `members`
//! and `session` are (MFE-11): the server's [`Orgs`] and the browser's
//! `OrgsClient` (the app's org switcher).
//!
//! Its methods hold only the call: who may, and what the store answers —
//! the logic is the store's (`store/orgs.rs`, MENGER-29).
//!
//! **Under login** (AUTH-7): `list` is a viewer's (and an editor's) — the
//! organizations the caller holds a role in, every one for a role on `*`.
//! `create` and `delete` are unlisted, so admin's alone (admin holds every
//! grant): `create` needs admin on `*` (a site admin), and names the new
//! organization's first admin; `rename` and `delete` need admin on the
//! organization (`acme:`) or on `*` — ACCESS-72: `rename` is an editor's
//! grant too, so the owner of a person's own organization (always its
//! editor) renames it, and no other. An organization the
//! caller holds no role in is `not_found`, never refused by name (ORG-4:
//! another org's names are not a stranger's to learn). Login off: every
//! caller reaches every organization, as everything else.

use crate::orgs::OrgsEvent;
// ACCESS-8: every parameter a type (MACRO-12's `typed_params` holds it).
use crate::address::OrgId;
use crate::vocab::Principal;
#[cfg(feature = "server")]
use crate::access::{Access, VerifiedUser};
#[cfg(feature = "server")]
use crate::vocab::GrantedBy;
#[cfg(feature = "server")]
use crate::store::{Authority, Store, StoreError};
#[cfg(feature = "server")]
use async_stream::stream;
#[cfg(feature = "server")]
use futures::Stream;
#[cfg(feature = "server")]
use plexus_rpc::core::plexus::{AuthContext, Reach};
#[cfg(feature = "server")]
use std::sync::Arc;

/// The activation. Server-only: it holds the store and the rule.
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct OrgsActivation {
    store: Arc<Store>,
    access: Access,
}

#[cfg(feature = "server")]
impl OrgsActivation {
    /// ACCESS-24: a test's, behind [`Access::for_tests`].
    #[cfg(any(test, feature = "test-support"))]
    pub fn new(store: Arc<Store>) -> Self {
        let access = Access::for_tests();
        access.attach(Arc::clone(&store));
        Self::with_access(store, access)
    }

    /// Behind [`Access`].
    pub fn with_access(store: Arc<Store>, access: Access) -> Self {
        Self { store, access }
    }
}

/// A store refusal as the one event it is — an organization there is not
/// is `not_found`.
#[cfg(feature = "server")]
fn refused(e: StoreError, name: &str) -> OrgsEvent {
    match e {
        StoreError::NoOrg(_) => OrgsEvent::NotFound { name: name.trim().to_string() },
        e => OrgsEvent::Error { message: e.to_string() },
    }
}

/// The organization `name` names, when `caller` administers it (or `*`) —
/// or, with `owner`, owns it (ACCESS-72): `Err` is the event to answer —
/// `not_found` when it holds no role there (or there is none), a refusal
/// when it holds one but not admin.
#[cfg(feature = "server")]
fn administered(store: &Store, caller: &VerifiedUser, name: &str, owner: bool) -> Result<(crate::orgs::Org, Authority), OrgsEvent> {
    let not_found = || OrgsEvent::NotFound { name: name.trim().to_string() };
    let org = store.org(name).ok_or_else(not_found)?;
    if caller.orgs().is_some_and(|held| !held.contains(&org.name)) {
        return Err(not_found());
    }
    // ACCESS-79: an owner is admin of their own organization, and is still
    // answered as its owner — a taken name told without saying whose
    // (ACCESS-72) — unless they administer everything.
    if let Some(Ok(o)) = owner.then(|| caller.owner_of(&org.name, store)).filter(|_| caller.admin_of(&crate::members::Scope::Everywhere, store).is_err()) {
        return Ok((org, o.into()));
    }
    // ACCESS-11: admin on it, the proof the store's write takes.
    match caller.admin_of(&crate::members::Scope::Org(org.name.clone()), store) {
        Ok(a) => Ok((org, a.into())),
        _ => Err(OrgsEvent::Error { message: format!("{} needs admin on {}: (or on *)", caller.principal().as_str(), org.name) }),
    }
}

// Not `#[cfg]`-gated: the client-only build needs it too (see activation.rs).
menger_tickets_client::declare_orgs!(r#"feature = "server""#);
