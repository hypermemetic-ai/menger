//! ACCESS-19: what the `members` methods do, beside the activation (its
//! `impl` keeps only the methods — MENGER-29, ACCESS-13's frame). Each
//! takes the [`VerifiedUser`] the dispatch resolved.

use crate::access::{Access, AdminOf, VerifiedUser};
use crate::members::{Grant, MembersEvent, Role, Scope};
use crate::store::Store;
use crate::vocab::{GrantedBy, Grantee, Principal, TeamName};
use async_stream::stream;
use futures::Stream;
use std::sync::Arc;

fn grant_event(grant: Grant) -> MembersEvent {
    MembersEvent::Grant { grant }
}

/// A scope named by text, as the store keeps it (ORG-4:
/// `hypermemetic:IDENTITY`) — refused in band.
fn scope_of(store: &Store, text: &str) -> Result<Scope, MembersEvent> {
    store.scope_named(text).map_err(|e| MembersEvent::Error { message: e.to_string() })
}

/// ACCESS-11: admin on the stored scope `scope`, minted against the tree as
/// it stands — what a grant or a revoke on it takes; refused in words.
fn admin_on(store: &Store, user: &VerifiedUser, scope: &Scope) -> Result<AdminOf, MembersEvent> {
    user.admin_of(scope, store).map_err(|r| MembersEvent::Error { message: r.to_string() })
}

/// `members.mine`: who the caller is, then each grant it holds.
pub(super) fn mine_stream(access: Access, user: VerifiedUser) -> impl Stream<Item = MembersEvent> + Send + 'static {
    stream! {
        yield MembersEvent::Me { principal: Some(user.principal_text()), name: user.name().map(str::to_string), admin_everywhere: user.administers("*") };
        // ACCESS-73: the note they left for the admins, while they wait.
        if let Some(n) = access.note_of(user.principal().as_str()) {
            yield MembersEvent::Note { note: n.note, at: n.at };
        }
        // ACCESS-22: the teams it is in, before the grants each holds.
        for team in access.teams_of(user.principal().as_str()) {
            yield MembersEvent::Team { team };
        }
        for g in access.grants_of(user.principal()) {
            yield grant_event(g);
        }
    }
}

/// `members.list`: AUTH-7 — the gate admitted `members.list` held somewhere
/// (admin on a shortcode); the grants listed are those on scopes where it
/// is held, as it stands.
pub(super) fn list_stream(store: Arc<Store>, access: Access, user: VerifiedUser, scope: Option<String>) -> impl Stream<Item = MembersEvent> + Send + 'static {
    stream! {
        let only = match scope.as_deref().map(|s| scope_of(&store, s)).transpose() {
            Ok(s) => s,
            Err(refused) => {
                yield refused;
                return;
            }
        };
        let mut grants = access.stored();
        for admin in access.admins() {
            grants.extend(access.grants_of(&admin).into_iter().filter(|g| g.granted_by == GrantedBy::Operator));
        }
        grants.sort_by_cached_key(|g| (g.principal.to_string(), g.scope.text()));
        let held = |s: &Scope| user.gate_reach().is_none_or(|r| r.allows(&s.text()));
        for g in grants {
            if only.as_ref().is_none_or(|o| *o == g.scope) && held(&g.scope) {
                yield grant_event(g);
            }
        }
    }
}

/// ACCESS-22: who a grant or a revoke names — a principal or a team,
/// exactly one. ACCESS-57: or everyone signed in (`everyone: true`).
pub(super) type Named = (Option<Principal>, Option<TeamName>, Option<bool>);

fn grantee(named: Named) -> Result<Grantee, MembersEvent> {
    match named {
        (Some(p), None, None | Some(false)) => Ok(Grantee::Principal(p)),
        (None, Some(t), None | Some(false)) => Ok(Grantee::Team(t)),
        (None, None, Some(true)) => Ok(Grantee::Everyone),
        _ => Err(MembersEvent::Error { message: "name a principal, a team or everyone (--principal, --team or --everyone true), one of the three".into() }),
    }
}

/// `members.grant`: ACCESS-11 — admin on the scope as it stands (ACCESS-3
/// #2, #11), the grant signed by the caller. ACCESS-22: to a principal or
/// a team, as the same rule. ACCESS-57: or to everyone signed in (the
/// store refuses everyone admin).
pub(super) async fn grant(store: Arc<Store>, access: Access, user: VerifiedUser, named: Named, scope: String, role: Role) -> MembersEvent {
    let principal = match grantee(named) {
        Ok(g) => g,
        Err(refused) => return refused,
    };
    let scope = match scope_of(&store, &scope) {
        Ok(s) => s,
        Err(refused) => return refused,
    };
    let admin = match admin_on(&store, &user, &scope) {
        Ok(a) => a,
        Err(refused) => return refused,
    };
    let granted_by = GrantedBy::Principal(user.principal().clone());
    let grant = Grant { principal, scope, role, granted_by, at: chrono::Utc::now().timestamp() };
    match store.grant(admin, grant).await {
        Ok(g) => {
            access.granted(&g.principal.to_string());
            grant_event(g)
        }
        Err(e) => MembersEvent::Error { message: e.to_string() },
    }
}

/// `members.revoke`: ACCESS-11 — admin on the scope as it stands.
pub(super) async fn revoke(store: Arc<Store>, user: VerifiedUser, named: Named, scope: String) -> MembersEvent {
    let principal = match grantee(named) {
        Ok(g) => g,
        Err(refused) => return refused,
    };
    let scope = match scope_of(&store, &scope) {
        Ok(s) => s,
        Err(refused) => return refused,
    };
    let admin = match admin_on(&store, &user, &scope) {
        Ok(a) => a,
        Err(refused) => return refused,
    };
    match store.revoke(admin, principal.clone(), scope.clone()).await {
        Ok(existed) => MembersEvent::Revoked { principal, scope, existed },
        Err(e) => MembersEvent::Error { message: e.to_string() },
    }
}

/// `members.requests`: ACCESS-19 (ACCESS-3 #10; ACCESS-1's second question,
/// as proposed) — the waiting list is every sign-in, whatever it came for,
/// so only a holder on `*` reads it. KEEL-48: the method is `everywhere`,
/// so the gate refuses anyone else (an admin of a shortcode, a role an admin
/// edited) before this runs.
pub(super) fn requests_stream(access: Access) -> impl Stream<Item = MembersEvent> + Send + 'static {
    stream! {
        // ACCESS-73: each with the note they left, and those whose note outlived the list.
        for (w, n) in access.waiting_noted() {
            let (note, noted_at) = n.map_or((None, None), |n| (Some(n.note), Some(n.at)));
            yield MembersEvent::Waiting { principal: w.principal, name: w.name, provider: w.provider, since: w.since, note, noted_at };
        }
    }
}

/// ACCESS-73: `members.note` — the caller's note for the admins, kept over
/// the one before; refused in words to a caller who holds a grant of their
/// own, and for a blank one (the parameter's type refuses one over 1 KiB).
pub(super) async fn note_stream(access: Access, user: VerifiedUser, note: Option<String>) -> MembersEvent {
    match access.leave_note(&user, note).await {
        Ok(n) => MembersEvent::Note { note: n.note, at: n.at },
        Err(message) => MembersEvent::Error { message },
    }
}

/// TETHER-12, ACCESS-80: `members.pairing` — the gate admitted an admin of
/// some organization; the keys that wait whose pairing code is `code`, each
/// with the note it left, and none of the rest of the list (read with the
/// notes, so an ask outlives a restart). A code is 40 bits of the key's
/// hash: naming one tells only who shows it, as the terminal beside the
/// person does.
pub(super) fn pairing_stream(access: Access, code: crate::vocab::PairingCode) -> impl Stream<Item = MembersEvent> + Send + 'static {
    stream! {
        for (w, n) in access.waiting_noted().into_iter().filter(|(w, _)| crate::pairing::code(&w.principal).as_deref() == Some(code.as_str())) {
            let (note, noted_at) = n.map_or((None, None), |n| (Some(n.note), Some(n.at)));
            yield MembersEvent::Waiting { principal: w.principal, name: w.name, provider: w.provider, since: w.since, note, noted_at };
        }
    }
}

/// ACCESS-80: `members.pair` — the caller's pairing code, and its ask kept
/// as its note while it holds nothing (so `pairing` finds it after a
/// restart). A caller that is no key has no code: refused in words.
pub(super) async fn pair_stream(access: Access, user: VerifiedUser, note: Option<String>) -> MembersEvent {
    let principal = user.principal().as_str().to_string();
    let Some(code) = crate::pairing::code(&principal) else {
        return MembersEvent::Error { message: "only a key is paired: you are signed in as a person, and hold what you hold already".into() };
    };
    let waiting = access.leave_note(&user, Some(note.unwrap_or_else(|| "asks to be connected".into()))).await.is_ok();
    MembersEvent::Pair { code, principal, waiting }
}
