//! IDENTITY-21: the members vocabulary — who may see and change what, in
//! menger's own terms. Wasm-safe, like [`crate::comments`]: the app reads it
//! through the generated `MembersClient`.
//!
//! The IdP says who someone is; menger decides what they may do. A
//! **grant** gives a principal a [`Role`] on a **scope**: a shortcode, which
//! covers every shortcode hosted under it (the filter language's `under`),
//! or `*`, every ticket. ACCESS-21: or one ticket alone (`MENGER-12`: not
//! its parent, not its children), or a ticket and its subtree (`under
//! MENGER-12`), each kept by the ticket's key.
//!
//! | role | may |
//! | --- | --- |
//! | `viewer` | read under the scope, and comment |
//! | `editor` | also create and change tickets, and answer inputs |
//! | `admin` | also grant and revoke roles on the scope |
//! | `deployer` | read under the scope, and record its deployments — a CI's key (DEPLOY-14) |

use crate::address::{Address, OrgId, ShortcodeId, TicketId};
use crate::vocab::{GrantedBy, Grantee, Principal, RequestId, RequestState, TeamName};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// A role. Viewer, editor and admin are ordered, each including the ones
/// before it. DEPLOY-14: `deployer` stands beside that line — a viewer's
/// reads and `deployments.record`, nothing an editor may do — so a CI's key
/// can be granted exactly what recording a deployment needs; its place in
/// the order is only for sorting. CHAT-16: `chatter` stands apart too — the
/// chats it is in on the scope (read and post), nothing of the tickets: a
/// chat-only grant, made by an admin's add (`chats.add --grant chat`). (What each role may is the gate's,
/// declared on each activation with `roles(...)`; this names the role a
/// membership holds.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// CHAT-16: chat only.
    Chatter,
    /// Private ACP attachments, with no ticket permissions.
    AgentUser,
    Viewer,
    Deployer,
    Editor,
    Admin,
}

impl Role {
    pub const fn as_str(self) -> &'static str {
        match self {
            Role::AgentUser => "agent_user",
            Role::Chatter => "chatter",
            Role::Viewer => "viewer",
            Role::Deployer => "deployer",
            Role::Editor => "editor",
            Role::Admin => "admin",
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Role {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "agent_user" => Ok(Role::AgentUser),
            "chatter" => Ok(Role::Chatter),
            "viewer" => Ok(Role::Viewer),
            "deployer" => Ok(Role::Deployer),
            "editor" => Ok(Role::Editor),
            "admin" => Ok(Role::Admin),
            other => Err(format!("unknown role `{other}` — the roles are viewer, editor, admin, deployer, chatter, agent_user")),
        }
    }
}

/// Every ticket: the scope a grant names to cover all of them.
pub const EVERYWHERE: &str = "*";

/// ORG-4: a grant's scope as stored (ACCESS-37's grammar) — `*`; an
/// organization, `org:`, every ticket in it; or a shortcode in one,
/// `org:ID`, by the shortcode's identity ([`ShortcodeId`]: its code for
/// every shortcode made before ORG-3, `CODE.N` for a namesake), covering
/// it and every shortcode hosted under it. A reader writes a shortcode by
/// any short form of its address (`acme:MENGER/THEME`, `IDENTITY`); the
/// store keeps it by identity, so a grant follows its shortcode wherever
/// its root moves, and an org's rename rewrites the org part.
///
/// ACCESS-21 adds the last two of ACCESS-37's forms — `under ID` (a ticket
/// and its subtree, wherever it moves) and `ID` (the ticket alone) — each by
/// the ticket's key ([`TicketId`]), so a grant follows its ticket through
/// `set_parent` and `set_kind`: every place that reads a scope matches on
/// this enum, so a form does not compile until each says what it means.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Scope {
    Everywhere,
    Org(OrgId),
    Shortcode { org: OrgId, id: ShortcodeId },
    /// ACCESS-21: `under ID` — the ticket and every ticket below it.
    Under(TicketId),
    /// ACCESS-21: `ID` — the ticket alone: not its parent, not its children.
    Ticket(TicketId),
}

/// ACCESS-21: the word before a ticket's key in a subtree's scope.
pub const UNDER: &str = "under ";

/// ACCESS-21: whether `text` is a ticket's key as a scope keeps it — upper
/// case, `CODE-N` (ORG-9: split at its last hyphen; `CODE.N-M` for a
/// namesake's), no organization.
fn stored_key(text: &str) -> bool {
    !text.contains(':')
        && text.len() <= 64
        && crate::address::split_key(text).is_some()
        && text.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
}

impl Scope {
    /// A stored scope's text read back — `None` for text that is not one
    /// (a grant from before ORG-4, `IDENTITY`, which the first open
    /// rewrites as `hypermemetic:IDENTITY`).
    pub fn stored(text: &str) -> Option<Self> {
        let t = text.trim();
        if t == EVERYWHERE {
            return Some(Self::Everywhere);
        }
        // ACCESS-21: a ticket's subtree, or the ticket alone, by its key.
        if let Some(key) = t.strip_prefix(UNDER) {
            return stored_key(key).then(|| Self::Under(TicketId::new(key)));
        }
        if stored_key(t) {
            return Some(Self::Ticket(TicketId::new(t)));
        }
        let (org, rest) = t.split_once(':')?;
        let org = OrgId::new(org).ok()?;
        if rest.is_empty() {
            return Some(Self::Org(org));
        }
        // ORG-9: a shortcode's identity, its code by the one rule
        // (`SYNAPSE-CC`), `.N` after it for a namesake; never a ticket's key.
        let (code, n) = rest.split_once('.').unwrap_or((rest, "0"));
        let ok = rest.len() <= 48
            && crate::address::is_code(code)
            && !n.is_empty()
            && n.bytes().all(|b| b.is_ascii_digit())
            && rest.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'.' || b == b'-');
        ok.then(|| Self::Shortcode { org, id: ShortcodeId::new(rest) })
    }

    /// The text it is stored as, and the gate compares.
    pub fn text(&self) -> String {
        match self {
            Self::Everywhere => EVERYWHERE.to_string(),
            Self::Org(org) => format!("{org}:"),
            Self::Shortcode { org, id } => format!("{org}:{id}"),
            Self::Under(key) => format!("{UNDER}{key}"),
            Self::Ticket(key) => key.to_string(),
        }
    }

    /// The organization it names — `None` for `*`, and (ACCESS-21) for a
    /// ticket's scope, whose organization is its ticket's: the store's to
    /// say ([`crate::store::Store::org_of`]).
    pub fn org(&self) -> Option<&OrgId> {
        match self {
            Self::Everywhere | Self::Under(_) | Self::Ticket(_) => None,
            Self::Org(org) | Self::Shortcode { org, .. } => Some(org),
        }
    }

    /// ACCESS-21: the ticket it is on — `under ID`'s or `ID`'s key.
    pub fn ticket(&self) -> Option<&TicketId> {
        match self {
            Self::Under(key) | Self::Ticket(key) => Some(key),
            _ => None,
        }
    }
}

impl fmt::Display for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text())
    }
}

/// ACCESS-8: a stored scope's text read back ([`Scope::stored`]), or why it
/// is none — what deserializing one checks.
impl TryFrom<&str> for Scope {
    type Error = String;
    fn try_from(text: &str) -> Result<Self, String> {
        Self::stored(text).ok_or_else(|| {
            format!("`{}` is not a scope as kept: `*`, an organization (`acme:`), a shortcode in one by its identity (`acme:MENGER`), `under` a ticket's key (`under MENGER-12`) or a ticket's key (`MENGER-12`)", text.trim())
        })
    }
}

// ACCESS-8: on the wire as its text, the string it always was.
as_text!(Scope, "A grant's scope as kept: *, an organization (acme:), a shortcode in one by its identity (acme:MENGER), under a ticket's key (under MENGER-12: it and its subtree), or a ticket's key (MENGER-12: it alone)");

/// KEEL-48 (ONE-6): why `text` is a word the platform owns in a scope and
/// no scope of tickets — an address (`/tickets.*`, `/members`: a door on an
/// activation's methods, which holds no data) or `self` (the service
/// called: the platform reads it as `*`). menger's grants and ceilings are
/// on tickets, so every scope a reader writes refuses both, named, rather
/// than read `self` as a shortcode `SELF` or keep an address as data.
/// `None`: not one of them.
pub fn platform_word(text: &str) -> Option<String> {
    let t = text.trim();
    if t.starts_with('/') {
        return Some(format!(
            "`{t}` is an address — the platform's door on an activation's methods, never tickets; menger keeps grants on tickets: `*`, an organization (`acme:`), a shortcode (`acme:MENGER`), `under` a ticket or a ticket"
        ));
    }
    t.eq_ignore_ascii_case("self")
        .then(|| format!("`{t}` is the platform's word for the service called, which it reads as `*`; menger takes no scope by it — write `*`"))
}

/// A scope as a reader writes it, checked for its spelling only: `*`, an
/// organization (`acme:`), or a shortcode by any short form of its address
/// (`acme:MENGER/THEME`, `MENGER/THEME`, `IDENTITY`) — its codes upper
/// case. ORG-4: which shortcode it names, and in which organization, is
/// the store's to say ([`crate::store::Store::scope_named`]), which keeps
/// it as a [`Scope`]. ACCESS-21: or a ticket by any short form of its
/// address — `under MENGER-12` (it and its subtree) or `MENGER-12` (it
/// alone), which the store keeps by the ticket's key. Anything else is
/// refused.
pub fn scope_of(text: &str) -> Result<String, String> {
    let t = text.trim();
    if t == EVERYWHERE {
        return Ok(t.to_string());
    }
    if let Some(why) = platform_word(t) {
        return Err(why);
    }
    let refused = || {
        format!("`{t}` is not a scope: `*`, an organization (`acme:`), a shortcode in one (`acme:MENGER`, or `IDENTITY` where one organization has it), `under` a ticket (`under MENGER-12`: it and its subtree) or a ticket (`MENGER-12`: it alone)")
    };
    // ACCESS-21: a ticket's subtree — `under` and a ticket's address.
    if let Some(rest) = t.strip_prefix("under ").or_else(|| t.strip_prefix("UNDER ")) {
        return match Address::parse(rest.trim()) {
            Ok(a) if a.names_ticket() && rest.len() <= crate::vocab::ADDRESS_MAX => Ok(format!("{UNDER}{a}")),
            _ => Err(refused()),
        };
    }
    if Scope::stored(t).is_some_and(|s| matches!(s, Scope::Ticket(_))) {
        return Ok(t.to_string());
    }
    if let Some(org) = t.strip_suffix(':') {
        return OrgId::new(org).map(|o| format!("{o}:")).map_err(|_| refused());
    }
    if Scope::stored(t).is_some_and(|s| matches!(s, Scope::Shortcode { .. })) {
        return Ok(t.to_string());
    }
    match Address::parse(t) {
        // ACCESS-21: a ticket's address is the ticket alone. ACCESS-72: as
        // long as any address, an email's organization's included.
        Ok(a) if t.len() <= crate::vocab::ADDRESS_MAX => Ok(a.to_string()),
        _ => Err(refused()),
    }
}

/// ACCESS-21: whether a scope as [`scope_of`] spells it names a ticket —
/// `under` one, or one alone.
pub fn names_ticket(scope: &str) -> bool {
    let t = scope.trim();
    t.starts_with(UNDER) || (t != EVERYWHERE && !t.ends_with(':') && Address::parse(t).is_ok_and(|a| a.names_ticket()))
}

/// One grant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Grant {
    /// The Plexus principal: `idp:<uuid>`, `oidc:<provider>/<sub>`, `nostr:<hex>`
    /// — ACCESS-48: a [`Grantee`], so a team's grant (`team:<name>`,
    /// ACCESS-9) is one too.
    pub principal: Grantee,
    /// ORG-4: `*`, an organization (`acme:`), or a shortcode in one
    /// (`acme:MENGER`, by its identity). ACCESS-48: a [`Scope`] — a grant
    /// from before ORG-4 is a stored row the store's open rewrites before
    /// it is ever one of these (`store::members::Row`).
    pub scope: Scope,
    pub role: Role,
    /// The principal who granted it, or `--admin` for the operator's
    /// (`dev-login`, `auth.grant`: the server's own writers).
    pub granted_by: GrantedBy,
    /// When, unix seconds.
    pub at: i64,
}

/// ACCESS-22: a team — a named set of principals that holds grants as one
/// grantee (`team:<name>`): each member holds what it holds. Its name is
/// unique app-wide (so `team:<name>` names one), and it lives in one
/// organization (ACCESS-37), where `members teams list` shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Team {
    pub name: TeamName,
    pub org: OrgId,
    /// Who made it — a principal, or the operator's.
    pub created_by: GrantedBy,
    /// When, unix seconds.
    pub at: i64,
    /// How many principals are in it.
    pub members: u32,
}

/// ACCESS-22: one principal in a team.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TeamMember {
    pub team: TeamName,
    pub principal: Principal,
    /// Who added them.
    pub added_by: GrantedBy,
    /// When, unix seconds.
    pub at: i64,
}

/// ACCESS-66: a principal's request for a role in an organization — made
/// by any signed-in principal (`members.access.request`), decided by an
/// admin of the organization or of `*` (`approve`, `decline`), or taken
/// back (`withdraw`). One open request per principal, organization and
/// role; the absent fields are `null`. An admin's rows (`list`, and the
/// answers of `approve` and `decline`) name people as the directory does
/// (ACCESS-65): by `member`, an opaque id, and `name` — never a principal
/// ([`AccessRequest::for_admins`]); the requester's own (`mine`, `request`,
/// `withdraw`) by `principal`, the decider by `decided_by_member` and
/// `decided_by_name` ([`AccessRequest::for_requester`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AccessRequest {
    pub id: RequestId,
    /// Who asks — in the requester's own rows; `null` in an admin's.
    pub principal: Option<Principal>,
    /// Who asks, as `members.directory` names it — in an admin's rows; `null` in the requester's.
    pub member: Option<crate::vocab::MemberId>,
    /// Its display name when it asked, when it had one.
    pub name: Option<String>,
    /// The organization asked, by its name now.
    pub org: OrgId,
    /// The role asked for — never admin.
    pub role: Role,
    /// Why, in the requester's words.
    pub note: Option<String>,
    pub state: RequestState,
    /// When it was asked (the last time, for one asked again while open), unix seconds.
    pub asked_at: i64,
    /// When it was decided or withdrawn, unix seconds.
    pub decided_at: Option<i64>,
    /// Who decided it — only when it is no other person's principal: the
    /// requester's own withdrawal, or `--admin`.
    pub decided_by: Option<GrantedBy>,
    /// Who decided it, as `members.directory` names it.
    pub decided_by_member: Option<crate::vocab::MemberId>,
    /// The decider's display name when it decided, when it had one.
    pub decided_by_name: Option<String>,
    /// Why, in the deciding admin's words.
    pub decision_note: Option<String>,
    /// Where the role was granted, when it was: the organization, or a scope inside it.
    pub granted_scope: Option<Scope>,
}

impl AccessRequest {
    /// The row as an admin reads it: each principal in it replaced by its
    /// directory id, `member_of`'s (ACCESS-65's rule: an admin is handed
    /// opaque ids and a key only on `members.public_key`).
    pub fn for_admins(self, member_of: impl Fn(&Principal) -> crate::vocab::MemberId) -> Self {
        let decider = match &self.decided_by {
            Some(GrantedBy::Principal(p)) => Some(p.clone()),
            _ => None,
        };
        Self {
            member: self.principal.as_ref().map(&member_of),
            principal: None,
            decided_by_member: decider.as_ref().map(&member_of),
            decided_by: if decider.is_some() { None } else { self.decided_by },
            ..self
        }
    }

    /// The row as its requester reads it: its own `principal` kept; the
    /// decider named by `decided_by_member` and `decided_by_name`, and by
    /// `decided_by` only when that is no other person's principal (its own
    /// withdrawal, or `--admin`) — a requester is handed no admin's key, as
    /// an admin is handed none of the requester's (ACCESS-65).
    pub fn for_requester(self, member_of: impl Fn(&Principal) -> crate::vocab::MemberId) -> Self {
        let decider = match &self.decided_by {
            Some(GrantedBy::Principal(p)) => Some(p.clone()),
            _ => None,
        };
        let another = decider.as_ref().is_some_and(|d| self.principal.as_ref() != Some(d));
        Self {
            decided_by_member: decider.as_ref().map(&member_of),
            decided_by: if another { None } else { self.decided_by },
            ..self
        }
    }
}

/// ACCESS-66: what `members.access`'s methods yield.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AccessEvent {
    /// `request`'s answer: the request as kept (the same one, its note the
    /// later, when it was open already).
    Requested { request: AccessRequest },
    /// One request — a row of `mine` and of `list`.
    Request { request: AccessRequest },
    /// The end of a `mine` or `list` page: `next` is the `after` that reads
    /// on, `remaining` how many are beyond this page.
    Page { next: Option<RequestId>, remaining: u64 },
    /// `withdraw`'s answer.
    Withdrawn { request: AccessRequest },
    /// `approve`'s answer: the request closed as granted, and the grant as kept.
    Approved { request: AccessRequest, grant: Grant },
    /// `approve`'s answer when the requester holds another `role` on the
    /// `scope` it would grant on and `replace` was not true: nothing
    /// granted, the request still open. Approved with `replace: true`, the
    /// grant replaces it.
    Held { request: AccessRequest, role: Role, scope: Scope },
    /// `decline`'s answer.
    Declined { request: AccessRequest },
    /// A refusal, naming the problem; nothing was changed.
    Error { message: String },
}

impl plexus_client::FromClientError for AccessEvent {
    fn from_client_error(error: plexus_client::ClientError) -> Self {
        AccessEvent::Error { message: error.to_string() }
    }
}

/// What the `members` activation's methods yield.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MembersEvent {
    /// A grant as it stands (`list`, `mine`, and `grant`'s answer).
    Grant { grant: Grant },
    /// `revoke`'s answer: the grant that was removed, or `existed: false`.
    Revoked { principal: Grantee, scope: Scope, existed: bool },
    /// `requests`: someone signed in who holds no grant yet.
    Waiting {
        principal: String,
        name: Option<String>,
        provider: Option<String>,
        /// When they first signed in without access, unix seconds.
        since: i64,
        /// ACCESS-73: the note they left for the admins (`members.note`), when they left one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        note: Option<String>,
        /// ACCESS-73: when they wrote it, unix seconds.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        noted_at: Option<i64>,
    },
    /// ACCESS-80: `pair`'s answer — the caller's pairing code, for their
    /// person to type in the app, and whether the key still waits (`false`:
    /// it holds a role already).
    Pair { code: String, principal: String, waiting: bool },
    /// ACCESS-73: the note the caller left for the admins — `note`'s answer,
    /// and `mine`'s after `me` while they have one.
    Note { note: String, at: i64 },
    /// `mine`: who the caller is — before their teams and grants.
    Me { principal: Option<String>, name: Option<String>, admin_everywhere: bool },
    /// ACCESS-22: a team as it stands — `teams.list`, `teams.show`'s first,
    /// `teams.create` and `teams.rename`'s answer, and `mine`'s, one per
    /// team the caller is in (before its grants: a grant held through a team
    /// is the team's, `principal: team:<name>`).
    Team { team: Team },
    /// ACCESS-22: a principal in a team — `teams.show`'s, after the team;
    /// `teams.add`'s answer.
    TeamMember { member: TeamMember },
    /// ACCESS-22: `teams.remove`'s answer — whether they were in it.
    TeamLeft { team: TeamName, principal: Principal, existed: bool },
    /// ACCESS-22: `teams.delete`'s answer — the team, with every grant it
    /// held (`grants`, how many) and every member.
    TeamDeleted { team: TeamName, grants: u32, members: u32 },
    /// A refusal, naming the problem; nothing was changed.
    Error { message: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_are_ordered_and_named() {
        assert!(Role::Viewer < Role::Editor && Role::Editor < Role::Admin);
        assert_eq!("Editor".parse::<Role>(), Ok(Role::Editor));
        assert!("owner".parse::<Role>().is_err());
        // DEPLOY-14: a CI's key holds deployer, and it reads back as itself.
        assert_eq!("Deployer".parse::<Role>(), Ok(Role::Deployer));
        assert_eq!(Role::Deployer.as_str().parse::<Role>(), Ok(Role::Deployer));
    }

    #[test]
    fn a_scope_is_a_shortcode_or_everywhere() {
        assert_eq!(scope_of("identity").unwrap(), "IDENTITY");
        assert_eq!(scope_of("*").unwrap(), "*");
        for bad in ["", "a b", "x)", "under X", "under acme:", "under *", &"A".repeat(33), "Acme:", "acme:MENGER-"] {
            assert!(scope_of(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn access_21_a_scope_is_a_ticket_alone_or_under_one() {
        // As a reader writes it: any address of a ticket.
        assert_eq!(scope_of("identity-3").unwrap(), "IDENTITY-3");
        assert_eq!(scope_of("under identity-3").unwrap(), "under IDENTITY-3");
        assert_eq!(scope_of("under acme:menger/theme-3").unwrap(), "under acme:MENGER/THEME-3");
        assert_eq!(scope_of("acme:MENGER-1").unwrap(), "acme:MENGER-1");
        // As kept: by the ticket's key.
        let key = |k: &str| TicketId::new(k);
        assert_eq!(Scope::stored("under MNG-40"), Some(Scope::Under(key("MNG-40"))));
        assert_eq!(Scope::stored("MNG-40"), Some(Scope::Ticket(key("MNG-40"))));
        assert_eq!(Scope::stored("SYNAPSE-CC.2-3"), Some(Scope::Ticket(key("SYNAPSE-CC.2-3"))));
        for s in ["under MNG-40", "MNG-40", "SYNAPSE-CC-1"] {
            assert_eq!(Scope::stored(s).unwrap().text(), s);
        }
        assert_eq!(Scope::stored("under MNG-40").unwrap().ticket(), Some(&key("MNG-40")));
        assert_eq!(Scope::stored("MNG-40").unwrap().org(), None);
        // Not a key as kept: lower case, an org, a shortcode under `under`.
        for no in ["mng-40", "under mng-40", "under MNG", "under acme:MNG-40", "acme:MNG-40", "MNG", "under  MNG-40"] {
            assert_eq!(Scope::stored(no), None, "{no}");
        }
    }

    #[test]
    fn org_4_a_scope_names_an_org_or_a_shortcode_in_one() {
        assert_eq!(scope_of("acme:").unwrap(), "acme:");
        assert_eq!(scope_of("acme:menger/theme").unwrap(), "acme:MENGER/THEME");
        assert_eq!(scope_of("hypermemetic:MENGER.12").unwrap(), "hypermemetic:MENGER.12");
        assert_eq!(Scope::stored("*"), Some(Scope::Everywhere));
        assert_eq!(Scope::stored("acme:"), Some(Scope::Org(OrgId::new("acme").unwrap())));
        let sc = Scope::stored("hypermemetic:THEME.62").unwrap();
        assert_eq!((sc.text(), sc.org().map(OrgId::as_str)), ("hypermemetic:THEME.62".to_string(), Some("hypermemetic")));
        // A grant from before ORG-4, and anything that is no stored form.
        for old in ["IDENTITY", "acme:menger", "acme:MENGER/THEME", "Acme:"] {
            assert_eq!(Scope::stored(old), None, "{old}");
        }
    }

    // ── KEEL-48 (ONE-6): `/…` and `self` are the platform's ──────────

    /// What a reader may write as a scope is refused when it is the
    /// platform's word, and the refusal says whose.
    fn refused_as_the_platforms(text: &str) -> bool {
        scope_of(text).is_err_and(|why| why.contains("platform"))
    }

    #[test]
    fn a_member_is_granted_no_address_and_no_self() {
        for address in ["/tickets.*", "/tickets", "/members", "/auth.grant", "/MENGER", "/acme:", "/*", " /ui.* "] {
            assert!(refused_as_the_platforms(address), "{address}");
        }
        for word in ["self", "Self", "SELF"] {
            assert!(refused_as_the_platforms(word), "{word}");
        }
        // A shortcode called SELF is still a scope by its organization.
        assert_eq!(scope_of("acme:SELF").unwrap(), "acme:SELF");
    }

    /// Every form a grant is kept in, one of each.
    fn every_kept_form() -> Vec<Scope> {
        let acme = OrgId::new("acme").unwrap();
        vec![
            Scope::Everywhere,
            Scope::Org(acme.clone()),
            Scope::Shortcode { org: acme, id: ShortcodeId::new("MENGER.12") },
            Scope::Under(TicketId::new("MENGER-12")),
            Scope::Ticket(TicketId::new("MENGER-12")),
        ]
    }

    #[test]
    fn no_kept_scope_begins_with_a_slash_or_is_self() {
        for kept in every_kept_form() {
            let text = kept.text();
            assert!(!text.starts_with('/') && text != "self", "{text}");
            assert_eq!(Scope::stored(&text), Some(kept), "kept as it is written");
            assert_eq!(Scope::stored(&format!("/{text}")), None, "/{text} is no kept scope");
        }
        assert_eq!(Scope::stored("self"), None);
    }
}

/// MACRO-21: the emitted client implements the activation's trait; a client
/// failure is the in-band error, the last item of its stream.
impl plexus_client::FromClientError for MembersEvent {
    fn from_client_error(error: plexus_client::ClientError) -> Self {
        MembersEvent::Error { message: error.to_string() }
    }
}

/// ACCESS-69: how a member signs in, as their own last sign-in said it. A
/// provider says what it knows, so any of the four may be missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct MemberIdentity {
    /// The username the login provider gave.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// The email the login provider gave.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The login provider, e.g. workos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// How they signed in there, in the provider's word, e.g. githuboauth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
}

/// Permissions page results. Only an explicit reveal includes a public principal.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DirectoryEvent {
    /// Provider registration without a Menger grant; visible only to a global admin.
    Registered {
        member: crate::vocab::MemberId,
        identity: MemberIdentity,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        joined_at: Option<String>,
    },
    Entry {
        member: crate::vocab::MemberId,
        names: Vec<String>,
        scope: Scope,
        role: Role,
        operator: bool,
        has_key: bool,
        /// Account creation time reported by the identity provider (RFC 3339).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        joined_at: Option<String>,
        /// ACCESS-69: how this member signs in; absent when the service has kept nothing of it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        identity: Option<MemberIdentity>,
        /// ACCESS-77: this is the member's own organization (their admin in it, ACCESS-79, made at
        /// registration, sign-in or first grant), not access an admin gave; absent otherwise.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        personal: bool,
    },
    PublicKey { principal: Principal },
    /// ACCESS-77: `members.principal_of` — the principal a member id stands for (an admin of `*`'s).
    Principal { principal: Principal },
    Saved,
    Removed { existed: bool },
    Error { message: String },
}

/// A displayed member or an explicitly supplied new grantee.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DirectorySubject {
    Member(crate::vocab::MemberId),
    New(Grantee),
}
