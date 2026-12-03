use menger_notes::Seam;
use plexus_rpc::core::plexus::{AuthContext, PlexusError};
use plexus_rpc::macros::PlexusRequest;

use crate::store::{Failure, Result as StoreResult, Scope};

#[derive(PlexusRequest)]
pub struct StudyRequest {
    #[from_auth_context]
    pub auth: Option<AuthContext>,
}

#[derive(Clone)]
pub struct Callers;

#[derive(Clone)]
pub struct Caller(AuthContext);

impl Callers {
    pub async fn verify(&self, ctx: &AuthContext) -> std::result::Result<Caller, PlexusError> {
        if !ctx.is_authenticated() || ctx.principal().is_none() {
            return Err(PlexusError::Unauthenticated("sign in first".into()));
        }
        Ok(Caller(ctx.clone()))
    }
}

/// Ask the gate for this method's grant on the actual document's organization.
pub(crate) struct Access {
    pub caller: Caller,
    pub seam: Seam,
    pub grant: &'static str,
}

impl Access {
    pub async fn orgs(&self) -> StoreResult<Vec<String>> {
        self.seam.orgs(&self.caller.0).await.map_err(Failure::Service)
    }
}

impl Scope for Access {
    fn holds(&self, grant: &str, org: &str) -> StoreResult<bool> {
        self.seam.holds(&self.caller.0, grant, org).map_err(Failure::Service)
    }
    fn grant(&self) -> &'static str {
        self.grant
    }
}
