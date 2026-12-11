//! ACCESS-22: what the `members teams` methods do, beside the child (its
//! `impl` keeps only the methods — MENGER-29, ACCESS-13's frame). Each
//! takes the [`VerifiedUser`] the dispatch resolved.

use crate::access::{Access, AdminOf, VerifiedUser};
use crate::address::OrgId;
use crate::members::{MembersEvent, Scope};
use crate::store::{OnTeam, Store};
use crate::vocab::{GrantedBy, Principal, TeamName};
use async_stream::stream;
use futures::Stream;
use std::sync::Arc;

fn error(message: impl Into<String>) -> MembersEvent {
    MembersEvent::Error { message: message.into() }
}

/// Who signs a change: the caller's principal (ACCESS-24: always someone).
fn signer(user: &VerifiedUser) -> Result<GrantedBy, MembersEvent> {
    Ok(GrantedBy::Principal(user.principal().clone()))
}

/// KEEL-48: admin on `org` (or on `*`), as a proof — what making a team
/// takes, and every change to one; `orgs.rename`'s question.
fn org_admin(store: &Store, user: &VerifiedUser, org: &OrgId) -> Result<AdminOf, MembersEvent> {
    user.admin_of(&Scope::Org(org.clone()), store).map_err(|_| error(format!("{} needs admin on {org}: (or on *) — a team is its organization's admins'", user.principal().as_str())))
}

/// ACCESS-22, KEEL-48: admin on the team's organization — or, for who is
/// in a team that holds a grant (`members` true), admin on every scope it
/// holds, minted against the tree as it stands. The first scope missing is
/// named.
fn on_team(store: &Store, user: &VerifiedUser, team: &TeamName, members: bool) -> Result<OnTeam, MembersEvent> {
    signer(user)?;
    let org = store.team_org(team).filter(|o| in_reach(user, o)).ok_or_else(|| error(format!("no team {team}")))?;
    let refused = match org_admin(store, user, &org) {
        Ok(admin) => return Ok(OnTeam::of_org(admin)),
        Err(refused) => refused,
    };
    let scopes = store.team_scopes(team).unwrap_or_default();
    if !members || scopes.is_empty() {
        return Err(refused);
    }
    let admins = scopes
        .iter()
        .map(|s| user.admin_of(s, store).map_err(|_| error(format!("changing team {team} needs admin on its organization, or on every scope it holds — you are not admin on {s}"))))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(OnTeam::of_held(admins))
}

/// Whether `org` is one the caller holds a role in.
fn in_reach(user: &VerifiedUser, org: &OrgId) -> bool {
    user.orgs().is_none_or(|held| held.contains(org))
}

/// ACCESS-79: whether `user` reads the teams of `org` — an organization in
/// their reach where they hold the call's grant (an admin's) on something,
/// or `*`. Every person is admin of their own organization, so "an admin
/// somewhere" no longer says they are one here.
fn reads_teams_of(user: &VerifiedUser, org: &OrgId) -> bool {
    in_reach(user, org) && user.holds_call_in(org)
}

fn said<T>(r: Result<T, crate::store::StoreError>, ok: impl FnOnce(T) -> MembersEvent) -> MembersEvent {
    r.map_or_else(|e| error(e.to_string()), ok)
}

/// `teams.list`.
pub(super) fn list_stream(access: Access, user: VerifiedUser, org: Option<OrgId>) -> impl Stream<Item = MembersEvent> + Send + 'static {
    stream! {
        for team in access.teams(user.orgs().as_deref()) {
            if org.as_ref().is_none_or(|o| *o == team.org) && reads_teams_of(&user, &team.org) {
                yield MembersEvent::Team { team };
            }
        }
    }
}

/// `teams.show`: the team, its members, its grants on scopes the caller
/// administers.
pub(super) fn show_stream(access: Access, user: VerifiedUser, name: TeamName) -> impl Stream<Item = MembersEvent> + Send + 'static {
    stream! {
        let Some((team, members, grants)) = access.team(&name).filter(|(t, _, _)| reads_teams_of(&user, &t.org)) else {
            yield error(format!("no team {name}"));
            return;
        };
        yield MembersEvent::Team { team };
        for member in members {
            yield MembersEvent::TeamMember { member };
        }
        let held = |s: &Scope| user.gate_reach().is_none_or(|r| r.allows(&s.text()));
        for grant in grants.into_iter().filter(|g| held(&g.scope)) {
            yield MembersEvent::Grant { grant };
        }
    }
}

/// `teams.create`: admin on the organization (KEEL-48); in `org`, or the
/// caller's only one — V2-41: or its only one that is no person's own.
pub(super) async fn create(store: Arc<Store>, user: VerifiedUser, name: TeamName, org: Option<OrgId>) -> MembersEvent {
    let made = || -> Result<(AdminOf, GrantedBy, OrgId), MembersEvent> {
        let by = signer(&user)?;
        let org = match (org, user.orgs()) {
            (Some(o), _) if in_reach(&user, &o) => o,
            (Some(o), _) => return Err(error(format!("no organization {o} of yours"))),
            (None, Some(held)) if held.len() == 1 => held[0].clone(),
            (None, Some(held)) if held.iter().filter(|o| !store.is_personal(o)).count() == 1 => {
                held.into_iter().find(|o| !store.is_personal(o)).expect("counted one")
            }
            (None, Some(_)) => return Err(error("you are in more than one organization: name the team's with --org")),
            (None, None) => store.orgs().first().map(|o| o.name.clone()).ok_or_else(|| error("there is no organization"))?,
        };
        Ok((org_admin(&store, &user, &org)?, by, org))
    };
    match made() {
        Ok((admin, by, org)) => said(store.create_team(admin, name, &org, by).await, |team| MembersEvent::Team { team }),
        Err(refused) => refused,
    }
}

/// `teams.rename`.
pub(super) async fn rename(store: Arc<Store>, user: VerifiedUser, team: TeamName, to: TeamName) -> MembersEvent {
    match on_team(&store, &user, &team, false) {
        Ok(on) => said(store.rename_team(on, &team, to).await, |team| MembersEvent::Team { team }),
        Err(refused) => refused,
    }
}

/// `teams.delete`.
pub(super) async fn delete(store: Arc<Store>, user: VerifiedUser, team: TeamName) -> MembersEvent {
    match on_team(&store, &user, &team, false) {
        Ok(on) => said(store.delete_team(on, &team).await, |(grants, members)| MembersEvent::TeamDeleted { team, grants, members }),
        Err(refused) => refused,
    }
}

/// `teams.add`.
pub(super) async fn add(store: Arc<Store>, user: VerifiedUser, team: TeamName, principal: Principal) -> MembersEvent {
    let proofs = on_team(&store, &user, &team, true).and_then(|on| Ok((on, signer(&user)?)));
    match proofs {
        Ok((on, by)) => said(store.add_to_team(on, &team, &principal, by).await, |member| MembersEvent::TeamMember { member }),
        Err(refused) => refused,
    }
}

/// `teams.remove`.
pub(super) async fn remove(store: Arc<Store>, user: VerifiedUser, team: TeamName, principal: Principal) -> MembersEvent {
    match on_team(&store, &user, &team, true) {
        Ok(on) => said(store.remove_from_team(on, &team, &principal).await, |existed| MembersEvent::TeamLeft { team, principal, existed }),
        Err(refused) => refused,
    }
}
