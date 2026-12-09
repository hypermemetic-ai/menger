//! ACCESS-77: the `audit` methods' logic, and a record said on the wire
//! ([`said`]) — shared with `views`, whose trail is this record read for
//! one view.

use super::*;
use crate::audit::{Entry, Query};
use crate::views::{CallRecord, GateRecord, Named};
use futures::StreamExt;

/// The name `principal` goes by: the name a member was given, else how
/// they signed in, else a word for what they are. Never the principal.
pub(crate) fn name_of(store: &Store, principal: &str) -> String {
    if principal.is_empty() {
        return "no one signed in".into();
    }
    if let Some(n) = store.member_names(principal).into_iter().next() {
        return n;
    }
    let seen = store.registrations.read().expect("registration lock").get(principal).cloned();
    seen.and_then(|s| s.identity.username.or(s.identity.email))
        .unwrap_or_else(|| if principal.starts_with("key:") { "Unnamed key".into() } else { "Unnamed member".into() })
}

/// A kept record on the wire: the caller by id and name, the acting admin by name.
pub(crate) fn said(store: &Store, e: Entry) -> CallRecord {
    CallRecord {
        id: e.id, at_ms: e.at_ms, name: name_of(store, &e.principal), member: e.member, acting: e.acting.as_deref().map(|a| name_of(store, a)),
        view: e.view, door: e.door, method: e.method, named: e.named.into_iter().map(|(name, value)| Named { name, value }).collect(),
        write: e.write, outcome: e.outcome, error_kind: e.error_kind, ended_ms: e.ended_ms,
        gate: GateRecord {
            correlation_id: e.gate.correlation_id, kind: e.gate.kind, decision: e.gate.decision, deny_reason: e.gate.deny_reason, session: e.gate.session,
            chain: e.gate.chain.iter().map(|p| crate::audit::member_of(p)).collect(), roles: e.gate.roles, scope_required: e.gate.scope_required,
            latency_us: e.gate.latency_us, client_ip: e.gate.client_ip,
        },
    }
}

/// An admin of `*`, and not held below it by a ceiling.
pub(crate) fn global_admin(store: &Store, user: &VerifiedUser) -> bool {
    user.admin_of(&crate::members::Scope::Everywhere, store).is_ok() && user.gate_reach().is_none_or(|r| r.allows("*"))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn query(principal: Option<String>, method: Option<MethodName>, target: Option<AuditTarget>, since_ms: Option<i64>, until_ms: Option<i64>, after: Option<u64>, limit: Option<u32>, newest_first: bool) -> Query {
    Query {
        principal, method: method.map(MethodName::into_string), target: target.map(AuditTarget::into_string), since_ms, until_ms, after, newest_first,
        limit: limit.map(|l| l as usize), ..Default::default()
    }
}

/// The page: each call, then `page { next }` (none when it was the last).
async fn answer(audit: Option<Arc<Audit>>, store: Arc<Store>, q: Query) -> Vec<AuditEvent> {
    let Some(audit) = audit else {
        return vec![AuditEvent::Error { message: "this menger keeps no record of calls".into() }];
    };
    let limit = q.limit.unwrap_or(crate::audit::PAGE_MAX).clamp(1, crate::audit::PAGE_MAX);
    match audit.query(q).await {
        Ok(rows) => {
            let next = (rows.len() == limit).then(|| rows.last().map(|e| e.id)).flatten();
            let mut out: Vec<AuditEvent> = rows.into_iter().map(|e| AuditEvent::Call { call: said(&store, e) }).collect();
            out.push(AuditEvent::Page { next });
            out
        }
        Err(message) => vec![AuditEvent::Error { message }],
    }
}

pub(super) fn mine(audit: Option<Arc<Audit>>, store: Arc<Store>, user: VerifiedUser, mut q: Query) -> impl Stream<Item = AuditEvent> + Send + 'static {
    q.principal = Some(user.principal_text());
    futures::stream::once(answer(audit, store, q)).flat_map(futures::stream::iter)
}

pub(super) fn list(audit: Option<Arc<Audit>>, store: Arc<Store>, _access: Access, user: VerifiedUser, member: Option<MemberId>, mut q: Query) -> impl Stream<Item = AuditEvent> + Send + 'static {
    let admin = global_admin(&store, &user);
    q.member = member.map(MemberId::into_string);
    let answered = async move {
        if !admin {
            return vec![AuditEvent::Error { message: "Only an admin of everything reads everyone's calls.".into() }];
        }
        answer(audit, store, q).await
    };
    futures::stream::once(answered).flat_map(futures::stream::iter)
}
