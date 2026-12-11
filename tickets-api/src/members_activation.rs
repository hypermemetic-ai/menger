//! IDENTITY-21: the `members` activation — **the one declaration**, as
//! `tickets`, `comments` and `session` are (MFE-11): the server's
//! [`Members`] and the browser's `MembersClient`.
//!
//! Who holds which role on which scope, and the way an admin changes it.
//! An admin of a scope may grant and revoke roles on it and on every
//! shortcode hosted under it; `*` takes an admin of `*`. Grants are kept by
//! the store; `--admin` principals hold admin on `*` from the operator and
//! cannot be revoked here.
//!
//! AUTH-7: the protocol's `auth.grant`, `auth.revoke` and `auth.waiting`
//! say the same over the same table; this activation stays, unchanged on
//! the wire, for the browser app (its `MembersClient`). Its methods declare
//! no role: `list`, `grant`, `revoke` and `requests` are admin's (admin
//! holds every grant), `grant` and `revoke` held on their `scope` (the
//! target); `mine` is any signed-in caller's (the service's signed-in grants).
//!
//! ACCESS-19: **on the frame** (README "The frame", ACCESS-13) —
//! `auth = "required"`, `request = MengerRequest`; every method's caller a
//! [`VerifiedUser`] the dispatch resolves before the body; every description
//! a `///` doc; every body a few lines through `members_activation/streams.rs`.
//!
//! ACCESS-22: `teams` is its child, `members_activation/teams.rs` —
//! `members.teams.<method>` on the wire — and `grant` / `revoke` take a
//! `team` in place of a `principal`. ACCESS-66: `access`, its other child —
//! a principal asks an organization for a role.
//! ACCESS-73: `note`, any signed-in caller's — someone who holds nothing
//! leaves the admins a note, read on `requests`.

use crate::members::{DirectoryEvent, DirectorySubject, MembersEvent, Role};
use crate::vocab::MemberId;
// ACCESS-8: every parameter a type (MACRO-12's `typed_params` holds it).
use crate::vocab::{PairingCode, Principal, RequestNote, ScopeRef, TeamName};
#[cfg(feature = "server")]
use crate::access::{Access, MengerRequest, VerifiedUser};
#[cfg(feature = "server")]
use crate::store::Store;
#[cfg(feature = "server")]
use futures::Stream;
#[cfg(feature = "server")]
use std::sync::Arc;

// ACCESS-19: the methods' logic, beside the activation; ACCESS-22's child
// (not gated: its attribute emits `TeamsClient` in the client build) and
// its logic.
#[cfg(feature = "server")]
mod streams;
#[cfg(feature = "server")]
mod directory;
#[cfg(feature = "server")]
pub(crate) use directory::{id as member_id, viewable};
#[cfg(feature = "server")]
use streams::*;
mod teams;
pub use teams::TeamsClient;
#[cfg(feature = "server")]
mod team_streams;
mod access;
pub use access::AccessClient;
#[cfg(feature = "server")]
mod access_streams;

/// The activation. Server-only: it holds the store and the rule.
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct MembersActivation {
    store: Arc<Store>,
    access: Access,
}

#[cfg(feature = "server")]
impl MembersActivation {
    pub fn new(store: Arc<Store>, access: Access) -> Self {
        Self { store, access }
    }
}

// Not `#[cfg]`-gated: the client-only build needs it too (see activation.rs).
/// Who holds which role on which shortcode, and the way admins change it.
#[plexus_macros::activation(
    auth = "required",
    request = MengerRequest,
    typed_params,
)]
impl MembersActivation {
    /// Who you are, then your teams, then each grant you hold (a team's as team:<name>, everyone's as everyone).
    ///
    /// One `me { principal, name, admin_everywhere }`, then (ACCESS-22) one
    /// `team` per team the caller is in, then one `grant` per grant the
    /// caller holds — its own, each team's (`principal: team:<name>`) and
    /// (ACCESS-57) everyone's (`principal: everyone`).
    #[plexus_macros::method(group = "read")]
    pub async fn mine(&self, #[from_auth(self.access.verify)] user: VerifiedUser) -> impl Stream<Item = MembersEvent> + Send + 'static {
        mine_stream(self.access.clone(), user)
    }

    /// The grants on the scopes you administer, by principal then scope.
    ///
    /// Every grant on the scopes the caller administers, by principal then
    /// scope (`--admin` ones included); `scope` narrows to one. Needs admin
    /// somewhere.
    #[plexus_macros::method(group = "read")]
    pub async fn list(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Only this organization (acme:), shortcode, ticket (MENGER-12), subtree (under MENGER-12), or * (optional).
        scope: Option<ScopeRef>,
    ) -> impl Stream<Item = MembersEvent> + Send + 'static {
        list_stream(self.store.clone(), self.access.clone(), user, scope.map(String::from))
    }

    /// Grants this admin can manage, with display names, opaque member IDs and how each person signs in.
    #[plexus_macros::method(group = "admin")]
    pub async fn directory(&self, #[from_auth(self.access.verify)] user: VerifiedUser) -> impl Stream<Item = DirectoryEvent> + Send + 'static {
        futures::stream::iter(directory::entries(&self.store, &self.access, &user))
    }

    /// Reveal the public key of one member visible to this admin.
    #[plexus_macros::method(group = "admin")]
    pub async fn public_key(&self, #[from_auth(self.access.verify)] user: VerifiedUser, member: MemberId) -> impl Stream<Item = DirectoryEvent> + Send + 'static {
        futures::stream::iter([directory::reveal(&self.store, &self.access, &user, &member)])
    }

    /// The principal one member id stands for (admin of *): what the quota service asks to read a member's usage.
    #[plexus_macros::method(group = "admin", everywhere)]
    pub async fn principal_of(&self, #[from_auth(self.access.verify)] user: VerifiedUser, member: MemberId) -> impl Stream<Item = DirectoryEvent> + Send + 'static {
        futures::stream::iter([directory::principal_of(&self.store, &self.access, &user, &member)])
    }

    /// Set a member’s grant, or remove it when role is omitted.
    #[plexus_macros::method(group = "admin", target = "scope")]
    pub async fn set_access(&self, #[from_auth(self.access.verify)] user: VerifiedUser,
        subject: DirectorySubject, scope: ScopeRef, role: Option<Role>) -> impl Stream<Item = DirectoryEvent> + Send + 'static {
        let (store, access) = (self.store.clone(), self.access.clone());
        futures::stream::once(async move { directory::change(store, access, user, subject, scope, role).await })
    }

    /// Give a principal, a team or everyone signed in a role (viewer, editor, admin; deployer for a CI's key) on an organization, a shortcode in one, a ticket, a ticket's subtree, or *.
    ///
    /// Gives `principal` `role` on `scope` (a shortcode, `*`; ACCESS-21: a
    /// ticket alone, `MENGER-12`, or a ticket and everything under it,
    /// `under MENGER-12`, kept by the ticket's key so the grant follows it),
    /// replacing any role they held there. ACCESS-22: to `team` instead of
    /// `principal` (exactly one), its members hold it; ACCESS-57: to
    /// `everyone`, every signed-in principal holds it (never admin). Needs
    /// admin on the scope, as the tree stands (ACCESS-11's `AdminOf`: for a
    /// ticket's scope, admin on a scope that covers it). Yields the grant as
    /// kept, or an in-band `error`.
    #[plexus_macros::method(
        group = "admin",
        target = "scope",
        values(role = ["viewer", "editor", "admin", "deployer", "chatter", "agent_user"]),
        example(note = "make a person an editor on IDENTITY", params = r#"{"principal": "oidc:workos/user_01M4", "scope": "IDENTITY", "role": "editor"}"#),
        example(note = "make a team viewers of a ticket's subtree", params = r#"{"team": "release-crew", "scope": "under IDENTITY-12", "role": "viewer"}"#)
    )]
    pub async fn grant(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The Plexus principal, e.g. idp:c952acd3-…, oidc:auth0/google-oauth2|…, nostr:<hex> (or team).
        principal: Option<Principal>,
        /// ACCESS-22: a team instead of a principal, e.g. release-crew.
        team: Option<TeamName>,
        /// ACCESS-57: true — every signed-in principal instead (kept as `everyone`).
        everyone: Option<bool>,
        /// An organization (acme:), a shortcode in one (hypermemetic:IDENTITY, or IDENTITY — covers the shortcodes hosted under it), a ticket alone (IDENTITY-12), a ticket and its subtree (under IDENTITY-12), or *.
        scope: ScopeRef,
        /// viewer | editor | admin | deployer (a CI's key: the reads and ui.push, V2-7).
        role: Role,
    ) -> impl Stream<Item = MembersEvent> + Send + 'static {
        let (store, access) = (self.store.clone(), self.access.clone());
        futures::stream::once(async move { grant(store, access, user, (principal, team, everyone), scope.into(), role).await })
    }

    /// Take a principal's or a team's role on a scope (an organization, a shortcode, a ticket, a subtree, or *) away.
    ///
    /// Takes `principal`'s (ACCESS-22: or `team`'s; ACCESS-57: or
    /// `everyone`'s) role on `scope` away.
    /// Needs admin on the scope, as the tree stands. Yields `revoked {
    /// principal, scope, existed }`.
    #[plexus_macros::method(group = "admin", target = "scope")]
    pub async fn revoke(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The Plexus principal (or team).
        principal: Option<Principal>,
        /// ACCESS-22: a team instead of a principal.
        team: Option<TeamName>,
        /// ACCESS-57: true — everyone's grant instead.
        everyone: Option<bool>,
        /// An organization (acme:), a shortcode in one, a ticket (IDENTITY-12), a subtree (under IDENTITY-12), or *.
        scope: ScopeRef,
    ) -> impl Stream<Item = MembersEvent> + Send + 'static {
        let store = self.store.clone();
        futures::stream::once(async move { revoke(store, user, (principal, team, everyone), scope.into()).await })
    }

    /// Who signed in without a grant, waiting for an admin.
    ///
    /// Everyone who signed in and holds no grant yet, oldest first: one
    /// `waiting { principal, name, provider, since }` each. ACCESS-19: only
    /// an admin of `*` — the list is every sign-in, whatever shortcode it
    /// came for; KEEL-48: `everywhere` (plexus-macros 0.11.1), so the gate
    /// refuses anyone else before it runs — `forbidden` on `*`. Kept in
    /// memory, at most [`crate::access::WAITING_MAX`]: a restart forgets
    /// them until they come back.
    #[plexus_macros::method(group = "admin", everywhere)]
    pub async fn requests(&self, #[from_auth(self.access.verify)] _user: VerifiedUser) -> impl Stream<Item = MembersEvent> + Send + 'static {
        requests_stream(self.access.clone())
    }

    /// Leave the admins a note while you hold nothing yet: what you are asking for, at most 1 KiB; sent again, it replaces the one before.
    ///
    /// ACCESS-73: any signed-in caller's (`SIGNED_IN_GRANTS`); refused in
    /// band to one who holds a grant of their own (they ask with `access
    /// request`). Kept through a restart, read by an admin of `*` on
    /// `requests` and by its writer on `mine`, gone at their first grant.
    #[plexus_macros::method(group = "write")]
    pub async fn note(&self, #[from_auth(self.access.verify)] user: VerifiedUser,
        /// What you are asking for, in your own words (at most 1 KiB).
        note: RequestNote) -> impl Stream<Item = MembersEvent> + Send + 'static {
        futures::stream::once(note_stream(self.access.clone(), user, note.given()))
    }

    /// Ask to be connected: your pairing code, for your person to type in the app (Permissions, Connect an agent).
    ///
    /// ACCESS-80 (owner, 2026-12-11: "make it so agents can request keys"):
    /// a key that signed in and holds nothing asks here. It answers `pair {
    /// code, principal, waiting }` — the key's code ([`crate::pairing`]), and
    /// whether it still waits — and keeps `note` (else "asks to be
    /// connected") as its note, so the ask outlives a restart. A key that
    /// holds a role already is answered its code with `waiting: false` and
    /// nothing kept. Any signed-in caller's (`SIGNED_IN_GRANTS`); one that is
    /// not a key is refused in words.
    #[plexus_macros::method(group = "write")]
    pub async fn pair(&self, #[from_auth(self.access.verify)] user: VerifiedUser,
        /// What this agent is, for the person who connects it, e.g. kiln-bot on the laptop (optional, at most 1 KiB).
        note: Option<RequestNote>) -> impl Stream<Item = MembersEvent> + Send + 'static {
        futures::stream::once(pair_stream(self.access.clone(), user, note.and_then(|n| n.given())))
    }

    /// The agents waiting whose pairing code is this one (TETHER-12; ACCESS-80: the code `members pair` answers).
    ///
    /// One `waiting { principal, name, provider, since, note }` per key that
    /// waits whose code ([`crate::pairing`]) is `code` — none, one, or (at
    /// 40 bits, rarely) several; nothing else of the list. ACCESS-80: an
    /// admin's of any organization, not of `*` alone: the code is what its
    /// holder was given by the agent beside them, and it names that key
    /// only; the grant that follows is decided where it is made.
    #[plexus_macros::method(group = "admin")]
    pub async fn pairing(
        &self,
        #[from_auth(self.access.verify)] _user: VerifiedUser,
        /// The code members pair answers (and tether pair prints), as MMG4-2KLG (dash, case and spaces optional).
        code: PairingCode,
    ) -> impl Stream<Item = MembersEvent> + Send + 'static {
        pairing_stream(self.access.clone(), code)
    }

    /// Teams — a named set of principals that holds grants (ACCESS-22): `members.teams.*`.
    #[plexus_macros::child]
    fn teams(&self) -> teams::TeamsActivation {
        teams::TeamsActivation { store: Arc::clone(&self.store), access: self.access.clone() }
    }

    /// Requests for a role in an organization (ACCESS-66): `members.access.*`.
    #[plexus_macros::child]
    fn access(&self) -> access::AccessActivation {
        access::AccessActivation { store: Arc::clone(&self.store), access: self.access.clone() }
    }
}
