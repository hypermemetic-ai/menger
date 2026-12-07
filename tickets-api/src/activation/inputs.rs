//! ACCESS-14: `tickets inputs` — a ticket's inputs (INPUT-3), a child of
//! `tickets` on the frame (README "The frame"): `list` (was `tickets.inputs`),
//! `answer`, `clear` (was `clear_answer`), `close` (was `close_input`),
//! `reopen` (was `reopen_input`), and `ask` (APP-90: a question filed as a
//! text input). Reached as `tickets.inputs.<method>`; its
//! grants are `inputs.<method>`, listed in its own `roles(...)`; the
//! parent's client reaches it as `client.inputs()` (MACRO-16).
//!
//! ACCESS-3 #12: an answer's and a clear's `source` is the server's to say,
//! from the verified caller ([`source_of`]) — no caller declares it.

use super::*;
#[cfg(feature = "server")]
use crate::types::AnswerSource;

/// The inputs child. Server-only: it holds the store.
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct InputsActivation {
    pub(super) store: Arc<Store>,
    pub(super) access: Access,
}

/// ACCESS-14 (ACCESS-3 #12): where an answer or a clear comes from, as the
/// server reads its caller — `app` for a person signed in through a
/// provider (a browser sign-in, or a session minted from one), `api` for
/// an agent's key (or a session minted from one) and for every call that
/// proves no one (login off). Never what the caller says.
#[cfg(feature = "server")]
pub(crate) fn source_of(caller: &VerifiedUser) -> AnswerSource {
    match caller.context() {
        Some(ctx) if ctx.is_authenticated() && ctx.get_metadata_string(crate::access::AGENT_KEY).is_none() => AnswerSource::App,
        _ => AnswerSource::Api,
    }
}

/// INPUT-3: who makes a change, as the server reads its caller — its
/// [`source_of`], its principal and the name it signed in with.
#[cfg(feature = "server")]
pub fn who_of(caller: &VerifiedUser) -> crate::store::Who {
    crate::store::Who { source: source_of(caller), by: Some(caller.principal_text()), name: caller.name().map(str::to_string) }
}

// The attribute is NOT `#[cfg]`-gated: it has to run in the client-only
// build too, or there would be no `InputsClient`.
menger_tickets_client::declare_inputs!(r#"feature = "server""#);

#[cfg(all(test, feature = "server"))]
mod tests {
    use super::*;
    use plexus_rpc::core::plexus::AuthContext;
    use serde_json::json;

    const ALICE: &str = "idp:c952acd3-60aa-4534-b2e3-83634591fee1";

    /// A caller signed in with `meta`, verified as the frame's resolver does.
    fn signed_in(meta: serde_json::Value) -> VerifiedUser {
        let access = Access::for_tests();
        access.attach(Arc::new(Store::new()));
        access.verify_now(&AuthContext::new(ALICE.into(), "s".into(), vec![], meta)).expect("signed in")
    }

    /// ACCESS-14 (ACCESS-3 #12): the server says where an answer comes
    /// from — a person signed in through a provider is `app`; an agent's
    /// key, and a call proving no one (login off), `api`.
    #[test]
    fn the_source_is_the_server_s_from_the_caller() {
        let op = Access::for_tests().test_admin();
        assert_eq!(source_of(&op), AnswerSource::Api, "an operator proved by no provider");
        let person = signed_in(json!({ "principal": ALICE, "provider": "idp", "name": "alice" }));
        assert_eq!(source_of(&person), AnswerSource::App, "a person through a provider");
        let agent = signed_in(json!({ "principal": ALICE, "provider": "key", "agent": "builder" }));
        assert_eq!(source_of(&agent), AnswerSource::Api, "an agent's key");
    }
}
