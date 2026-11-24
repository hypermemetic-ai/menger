//! Admit the slot before the published dispatcher opens its duplex input.
//! Returning a Plexus error here preserves the existing ACP item schema.
use super::AgentActivation;
use async_trait::async_trait;
use menger_tickets_api::{
    Store,
    access::{Access, Refusal},
};
use plexus_rpc::core::{
    plexus::{
        Activation, AuthContext, ChildRouter, Grant, PlexusError, PlexusStream, PluginSchema,
    },
    request::RawRequestContext,
};
use serde_json::Value;

#[derive(Clone)]
pub struct AgentService(AgentActivation);

impl AgentService {
    pub fn from_store(access: Access, store: &Store) -> anyhow::Result<Self> {
        Ok(Self(AgentActivation::from_store(access, store)?))
    }
}

#[async_trait]
impl Activation for AgentService {
    type Methods = <AgentActivation as Activation>::Methods;
    fn namespace(&self) -> &str {
        self.0.namespace()
    }
    fn version(&self) -> &str {
        self.0.version()
    }
    fn description(&self) -> &str {
        self.0.description()
    }
    fn methods(&self) -> Vec<&str> {
        self.0.methods()
    }
    fn method_help(&self, method: &str) -> Option<String> {
        self.0.method_help(method)
    }
    fn plugin_schema(&self) -> PluginSchema {
        self.0.plugin_schema()
    }
    fn into_rpc_methods(self) -> jsonrpsee::core::server::Methods {
        // Authenticated methods and Input methods are only exposed through call.
        self.0.into_rpc_methods()
    }

    async fn call(
        &self,
        method: &str,
        params: Value,
        auth: Option<&AuthContext>,
        raw: Option<&RawRequestContext>,
    ) -> Result<PlexusStream, PlexusError> {
        // Both methods used to have one optional parameter. Preserve the bare
        // name accepted by that dispatcher, and check the same normalized
        // object that reaches the generated two-parameter connect method.
        let params = if method == "connect" && params.is_string() {
            serde_json::json!({ "name": params })
        } else {
            params
        };
        if matches!(method, "attach" | "connect") {
            let ctx = auth.ok_or_else(|| PlexusError::Unauthenticated("sign in first".into()))?;
            let user = self.0.access.verify_on_an_org(ctx).await?;
            let caller = user.principal_text();
            let owner = match method {
                "connect" => params
                    .get("owner")
                    .and_then(Value::as_str)
                    .unwrap_or(&caller),
                _ => &caller,
            };
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .or_else(|| params.as_str())
                .unwrap_or("default");
            let grant = Grant::new(format!("agent.{method}"));
            if !self.0.policy.allows(&caller, owner, name, |scope| {
                user.check(&grant, scope).is_ok()
            }) {
                return Err(Refusal::Lacks("access to this agent is forbidden".into()).into());
            }
        }
        self.0.call(method, params, auth, raw).await
    }
}

#[async_trait]
impl ChildRouter for AgentService {
    fn router_namespace(&self) -> &str {
        self.namespace()
    }
    fn router_schema(&self) -> Option<PluginSchema> {
        Some(self.plugin_schema())
    }
    async fn get_child(&self, _: &str) -> Option<Box<dyn ChildRouter>> {
        None
    }
    async fn router_call(
        &self,
        method: &str,
        params: Value,
        auth: Option<&AuthContext>,
        raw: Option<&RawRequestContext>,
    ) -> Result<PlexusStream, PlexusError> {
        self.call(method, params, auth, raw).await
    }
}
