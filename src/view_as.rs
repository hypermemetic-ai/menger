//! ACCESS-77: one tab opened as a member, beside the admin's own sign-in.
//!
//! A browser's sign-in is the site's session cookie, which every tab sends;
//! a view-as session (`session.view_as`, held to `viewer@*`) must not
//! replace it. A page cannot set a header on its WebSocket, but its socket
//! path is its own: the users page sets the `menger_view_as` cookie scoped
//! to `/ws/as/<nonce>` and opens a tab that dials that path (the boot in
//! `ui/index.html`), so that tab alone presents it. [`ViewAsGate`] is the
//! upgrade's validator around plexus-login's: a `menger_view_as` cookie is
//! that view or nobody — the site's cookie beside it is never taken — and a
//! view-as session is admitted through that cookie alone, never as a bearer
//! or `access_token` (so `/mcp` and a script never hold one). Everything
//! else is the inner gate's, unchanged.

use std::sync::Arc;

use async_trait::async_trait;
use menger_tickets_api::access::{is_view_as, VIEW_AS_COOKIE};
use plexus_login::sessions::{cookie, Sessions};
use plexus_rpc::core::plexus::{AuthContext, SessionValidator};

/// The upgrade's validator: a view-as cookie's session, else the inner
/// gate's answer — never a view-as session through it.
pub struct ViewAsGate {
    inner: Arc<dyn SessionValidator>,
    sessions: Arc<Sessions>,
}

impl ViewAsGate {
    pub fn new(inner: Arc<dyn SessionValidator>, sessions: Arc<Sessions>) -> Self {
        Self { inner, sessions }
    }
}

#[async_trait]
impl SessionValidator for ViewAsGate {
    async fn validate(&self, value: &str) -> Option<AuthContext> {
        // Named at all (once, twice, empty): that view or nobody.
        let named = value.split(';').any(|pair| pair.split_once('=').is_some_and(|(name, _)| name.trim() == VIEW_AS_COOKIE));
        if named {
            return cookie(value, VIEW_AS_COOKIE).and_then(|token| self.sessions.get(token)).filter(is_view_as);
        }
        self.inner.validate(value).await.filter(|ctx| !is_view_as(ctx))
    }

    fn alive(&self, ctx: &AuthContext) -> Result<(), String> {
        self.inner.alive(ctx)
    }
}
