//! The Menger wire adapter for plexus-agent. rendezvous.rs is shared verbatim
//! with axon@1302bf8, agent/src/rendezvous.rs. Authentication and RPC types
//! belong to their respective Plexus protocol versions.
mod rendezvous;

use futures::{Stream, StreamExt};
use menger_tickets_api::access::{Access, MengerRequest, VerifiedUser};
use plexus_rpc::core::plexus::Input;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AcpMessage {
    /// One complete ACP JSON-RPC envelope as a single line.
    pub json: String,
}

/// A host name in the signed-in principal's private agent directory.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct AgentName(String);

#[derive(Clone)]
pub struct AgentActivation {
    access: Access,
    broker: rendezvous::Rendezvous,
}

impl AgentActivation {
    pub fn new(access: Access) -> Self {
        Self {
            access,
            broker: Default::default(),
        }
    }

    fn exchange(
        &self,
        attach: bool,
        user: VerifiedUser,
        name: Option<String>,
        messages: Input<AcpMessage>,
    ) -> impl Stream<Item = AcpMessage> + Send + 'static {
        self.broker
            .exchange(
                attach,
                user.principal_text(),
                name,
                messages.map(|m| m.json).boxed(),
            )
            .map(|json| AcpMessage { json })
    }
}

// LCLIENT-10: the role is an organization's (owner, 2026-11-22: "agent user
// is bound to the org"). No method is marked `everywhere`, so the gate
// admits a caller that holds the grant somewhere, and the resolver holds it
// to `*` or an organization itself: a role on a shortcode or a ticket is
// refused, typed, naming the organization. Pairing stays by principal.
#[plexus_macros::activation(namespace = "agent", version = "0.1.0", auth = "required", request = MengerRequest, typed_params,
    roles(agent_user = ["attach", "connect", "available", "whoami"]))]
impl AgentActivation {
    /// Offer a local ACP agent under your signed-in Menger principal.
    #[plexus_macros::method(input_window = 8)]
    pub async fn attach(
        &self,
        #[from_auth(self.access.verify_on_an_org)] user: VerifiedUser,
        name: Option<AgentName>,
        messages: Input<AcpMessage>,
    ) -> impl Stream<Item = AcpMessage> + Send + 'static {
        self.exchange(true, user, name.map(|n| n.0), messages)
    }

    /// Connect to your named agent; an offline call waits until matched or cancelled.
    #[plexus_macros::method(input_window = 8)]
    pub async fn connect(
        &self,
        #[from_auth(self.access.verify_on_an_org)] user: VerifiedUser,
        name: Option<AgentName>,
        messages: Input<AcpMessage>,
    ) -> impl Stream<Item = AcpMessage> + Send + 'static {
        self.exchange(false, user, name.map(|n| n.0), messages)
    }

    /// Available agent names for this user, one item per name.
    #[plexus_macros::method]
    pub async fn available(
        &self,
        #[from_auth(self.access.verify_on_an_org)] user: VerifiedUser,
    ) -> impl Stream<Item = String> + Send + 'static {
        futures::stream::iter(self.broker.available(&user.principal_text()))
    }

    /// The verified Menger principal used to match this connection.
    #[plexus_macros::method]
    pub async fn whoami(
        &self,
        #[from_auth(self.access.verify_on_an_org)] user: VerifiedUser,
    ) -> impl Stream<Item = String> + Send + 'static {
        futures::stream::iter([user.principal_text()])
    }
}
