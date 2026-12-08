//! ACCESS-77: an admin of `*` views the app as a member, read-only.
//!
//! `session.view_as` mints a session for the member's principal held to the
//! ceiling `viewer@*` ([`VIEW_AS_CEILING`]): the gate intersects the
//! member's reach with it, so every method a viewer does not hold is refused
//! wherever the member holds it. The signed-in methods the gate admits
//! whatever the ceiling (menger's `SIGNED_IN_GRANTS`) are held to those that
//! read or end the view ([`VIEW_AS_SIGNED_IN`]; menger's call layer refuses
//! the rest), and a view-as session mints no other session
//! ([`Access::mint`]). It lasts [`VIEW_AS_TTL_SECS`], is marked
//! ([`VIEW_AS_KEY`], naming the acting admin) and is logged at its start.
//! Verifying it changes nothing of the member's: no waiting-list entry, no
//! name or sign-in noticed.

use super::*;

/// The metadata key a view-as session carries: the acting admin's principal.
pub const VIEW_AS_KEY: &str = "menger_view_as";

/// The cookie a view-as tab presents its session in, scoped by the page to
/// its own socket path (`/ws/as/<nonce>`), so no other tab sends it.
pub const VIEW_AS_COOKIE: &str = "menger_view_as";

/// How long a view lasts: half an hour.
pub const VIEW_AS_TTL_SECS: u64 = 30 * 60;

/// The view's ceiling: a viewer's grants, wherever the member holds more.
pub const VIEW_AS_CEILING: &str = "viewer@*";

/// The signed-in methods (those the gate admits whatever a ceiling says) a
/// view-as session may call: each reads, or ends the view. Every other
/// signed-in method — a request for a role, a note to the admins, a
/// cancelled upload, a minted session — is refused to it.
pub const VIEW_AS_SIGNED_IN: &[&str] = &[
    "session.whoami",
    "session.logout",
    "session.providers",
    "members.mine",
    "members.access.mine",
    "media.open_uploads",
    "quota.usage",
    "quota.history",
    "auth.whoami",
    "auth.logout",
    "auth.requires",
    "auth.providers",
];

/// The metadata key a view-as session carries its view's id under — the
/// record of calls holds its every call under (`crate::audit`, ACCESS-77).
pub const VIEW_ID_KEY: &str = "menger_view_id";

/// The view a view-as session's calls are kept under.
pub fn view_id(ctx: &AuthContext) -> Option<String> {
    is_view_as(ctx).then(|| ctx.get_metadata_string(VIEW_ID_KEY)).flatten()
}

/// Whether `ctx` is a view-as session.
pub fn is_view_as(ctx: &AuthContext) -> bool {
    ctx.metadata.get(VIEW_AS_KEY).is_some_and(|v| v.is_string())
}

/// Whether a view-as session is refused `method`, one of `signed_in` (the
/// methods the gate admits whatever the ceiling): any of them that neither
/// reads nor ends the view. A method outside `signed_in` is the ceiling's.
pub fn view_as_refuses(ctx: &AuthContext, method: &str, signed_in: &[&str]) -> bool {
    is_view_as(ctx) && signed_in.contains(&method) && !VIEW_AS_SIGNED_IN.contains(&method)
}

/// When a view-as session ends (unix seconds), or `None` for any other.
pub fn view_as_until(ctx: &AuthContext) -> Option<i64> {
    is_view_as(ctx).then(|| ctx.metadata.get("expires_at").and_then(|v| v.as_i64())).flatten()
}

impl Access {
    /// ACCESS-77: this menger opens no view as a member — the build without
    /// login, whose socket admits every tab as the local admin.
    pub fn without_view_as(mut self) -> Self {
        self.views_as = false;
        self
    }

    /// ACCESS-77: a session for `principal` (the member, shown as `name`),
    /// minted at `admin`'s asking — held to [`VIEW_AS_CEILING`], lasting
    /// [`VIEW_AS_TTL_SECS`], marked with `admin`'s principal and logged.
    /// Who may ask is the caller's to decide (an admin of `*`); a view-as
    /// session never may.
    pub fn mint_view_as(&self, admin: &VerifiedUser, principal: &str, name: &str, view: &str) -> Result<Minted, String> {
        let Some(minter) = self.minter.as_ref().filter(|_| self.views_as) else {
            return Err("this menger opens no view as a member: it is served without login".into());
        };
        if admin.context().is_some_and(is_view_as) {
            return Err("a view as a member opens no other view: exit it first".into());
        }
        let ceiling = self.ceiling_entry(VIEW_AS_CEILING)?;
        let acting = admin.principal_text();
        let meta = serde_json::json!({
            "principal": principal,
            "name": name,
            VIEW_AS_KEY: acting,
            VIEW_ID_KEY: view,
            CEILING_KEY: [[ceiling.clone()]],
        });
        let ctx = AuthContext::new(principal.to_string(), "mgs".into(), vec![], meta);
        let (token, expires_at) = minter.mint(ctx, VIEW_AS_TTL_SECS as i64)?;
        tracing::info!(target: "menger::view_as", admin = %acting, member = %principal, view, expires_at, "ACCESS-77: a view as a member started");
        Ok(Minted { token, principal: principal.to_string(), agent: None, name: Some(name.to_string()), expires_at, scope: vec![ceiling] })
    }
}
