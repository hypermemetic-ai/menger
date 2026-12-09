//! ACCESS-77: the `views` methods' logic — a view as the record keeps it
//! ([`crate::store::ViewKept`]) said as the wire's [`ViewRecord`]: the viewer
//! by name, the member by the users page's opaque id, never a principal.

use super::*;
use crate::store::ViewKept;
use crate::views::ViewRecord;
use crate::vocab::{Grantee, Principal};

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// The users page's id of the member viewed.
fn member_id(principal: &str) -> String {
    match principal.parse::<Principal>() {
        Ok(p) => crate::members_activation::member_id(&Grantee::Principal(p)).into_string(),
        Err(_) => String::new(),
    }
}

/// A kept view on the wire, with `calls` its trail.
fn record(v: ViewKept, calls: Vec<crate::views::CallRecord>) -> ViewRecord {
    let ended = v.ended(now());
    ViewRecord {
        member: member_id(&v.member), id: v.id, viewer: v.viewer_name, member_name: v.member_name, began: v.began,
        expires_at: v.expires_at, ended_at: ended.map(|(at, _)| at), ended: ended.map(|(_, how)| how.to_string()),
        acknowledged_at: v.acknowledged_at, calls,
    }
}

use crate::audit_activation::read::global_admin;

/// Whether `user` is the person `v` viewed.
fn theirs(v: &ViewKept, user: &VerifiedUser) -> bool {
    v.member == user.principal_text()
}

pub(super) fn mine(store: &Store, user: &VerifiedUser) -> Vec<ViewsEvent> {
    store.views_of(&user.principal_text()).into_iter().map(|v| ViewsEvent::View { view: record(v, Vec::new()) }).collect()
}

pub(super) async fn get(store: Arc<Store>, audit: Option<Arc<Audit>>, user: VerifiedUser, id: ViewId) -> ViewsEvent {
    let v = match store.view(id.as_str()) {
        Some(v) if theirs(&v, &user) || global_admin(&store, &user) => v,
        _ => return ViewsEvent::Error { message: "No view of you has this id.".into() },
    };
    let Some(audit) = audit else {
        return ViewsEvent::Error { message: "this menger keeps no record of calls".into() };
    };
    // Every call of the view, in order — a page of the record at a time.
    let mut calls = Vec::new();
    let mut after = None;
    loop {
        let q = crate::audit::Query { view: Some(v.id.clone()), after, ..Default::default() };
        match audit.query(q).await {
            Ok(rows) => {
                let full = rows.len() == crate::audit::PAGE_MAX;
                after = rows.last().map(|e| e.id);
                calls.extend(rows.into_iter().map(|e| crate::audit_activation::read::said(&store, e)));
                if !full {
                    break;
                }
            }
            Err(message) => return ViewsEvent::Error { message },
        }
    }
    ViewsEvent::View { view: record(v, calls) }
}

pub(super) fn of(store: &Store, user: &VerifiedUser, member: &MemberId) -> Vec<ViewsEvent> {
    if !global_admin(store, user) {
        return vec![ViewsEvent::Error { message: "Only an admin of everything reads the views of a member.".into() }];
    }
    let mut out: Vec<ViewsEvent> = store.all_views().into_iter().filter(|v| member_id(&v.member) == member.as_str()).map(|v| ViewsEvent::View { view: record(v, Vec::new()) }).collect();
    out.sort_by_key(|e| match e {
        ViewsEvent::View { view } => (view.began, view.id.clone()),
        _ => (0, String::new()),
    });
    out
}

pub(super) async fn acknowledge(store: Arc<Store>, user: VerifiedUser, id: ViewId) -> ViewsEvent {
    if user.context().is_some_and(crate::access::is_view_as) {
        return ViewsEvent::Error { message: "a view as a member writes nothing: the person viewed acknowledges it".into() };
    }
    match store.view(id.as_str()) {
        Some(v) if theirs(&v, &user) => match store.acknowledge_view(id.as_str(), now()).await {
            Ok(at) => ViewsEvent::Acknowledged { id: id.into_string(), at },
            Err(message) => ViewsEvent::Error { message },
        },
        _ => ViewsEvent::Error { message: "No view of you has this id.".into() },
    }
}

pub(super) fn watch(store: Arc<Store>, user: VerifiedUser) -> impl Stream<Item = ViewsEvent> + Send + 'static {
    let me = user.principal_text();
    let mut begun = store.views_begun();
    async_stream::stream! {
        loop {
            let id = match begun.recv().await {
                Ok(id) => id,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => return,
            };
            match store.view(&id) {
                Some(v) if v.member == me => match v.acknowledged_at {
                    Some(at) => yield ViewsEvent::Acknowledged { id, at },
                    None => yield ViewsEvent::Began { view: record(v, Vec::new()) },
                },
                _ => {}
            }
        }
    }
}
