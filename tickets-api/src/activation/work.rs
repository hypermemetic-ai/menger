//! ACCESS-17: `tickets work` — the order of work (WAVE-4, MENGER-31):
//! `ready` (was `tickets ready_set`), `waves`, `waves_under`, `waves_to`
//! and `blockers`, a `#[plexus_macros::child]` of `tickets` on the frame
//! (README "The frame"), mounted in `activation/mod.rs` as `fn work`.
//!
//! The methods are declarations: `///` docs on each method and parameter,
//! the caller a `VerifiedUser` the dispatch resolves, typed parameters, a
//! body that is one call to the helpers beside `activation/mod.rs` —
//! `reads.rs` (`ready_stream`, `blockers_stream`) and `waves.rs` (the wave
//! answers). Every read answers through the caller's reach (ACCESS-10): a
//! blocker out of it is counted (`hidden_blockers`), never resolved or
//! named; a wave's `waiting_on` names only tickets in reach.
//!
//! Its grants are `work.<method>` (its own namespace, listed in its own
//! `roles(...)`); the service's gate decides a call to `tickets.work.<method>`
//! by that dotted path, and seeds each role with the child's grants under
//! it (`tickets.work.ready`; MACRO-20).
//! Its tests are `activation/tests/work.rs`.

// The attribute runs in the client-only build too (it emits `WorkClient`);
// the crate's `server` feature gates the server half — this impl included —
// as `activation/mod.rs` says.
use super::*;

/// The order of work: what can start now, the waves, and what a ticket waits on.
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct WorkActivation {
    pub(super) store: Arc<Store>,
    pub(super) access: Access,
}

menger_tickets_client::declare_work!(r#"feature = "server""#);
