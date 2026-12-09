//! menger — a plan is a program whose leaves are prose.
//!
//! Plexus RPC backend for tickets, and the seed of a Plexus-native
//! reactive web framework: the same event streams that answer RPC calls
//! drive the browser shell.
//!
//! MFE-11: the tickets vocabulary, the store and the `tickets` activation
//! live in `menger-tickets-api` — the crate the browser app depends on
//! too, with the server half off — so there is exactly one declaration of
//! every method and event. This crate is the binary's half: the transport
//! wiring, the shell, and the builder that opens the store and registers
//! the activation.

mod builder;

/// COMPS-5: every definition the store holds registered in plexus-ui as the server starts.
pub mod backfill;

/// NOTES-3: what the docs service kept, moved to the notes service's names at the first start.
pub mod notes_move;

/// SCAFFOLD-3: menger's side of plexus-login's seam — `MengerAccess`
/// (the `LoginAccess` impl over `Access`), `SessionTable`, `offer`.
pub mod login_access;
pub use login_access::{login_names, offer, session_table, MengerAccess, SessionTable};

/// SCAFFOLD-3: the login lives in plexus-login; these keep its paths
/// (`menger::login::Provider`, `menger::sessions::Gate`, …), its generic
/// types named for menger's rules.
pub use plexus_login::{login, sessions};

/// AUTH-7: the protocol's `auth` activation's backend, over menger's rules.
pub mod auth_backend {
    pub use plexus_login::auth_backend::*;
    pub type MengerAuth = plexus_login::auth_backend::LoginAuth<crate::MengerAccess>;
}

/// IDENTITY-35: the dev sign-in, in menger's roles.
pub mod dev_login {
    pub use plexus_login::dev_login::*;
    pub type DevUser = plexus_login::dev_login::DevUser<crate::MengerAccess>;
    pub type DevLogin = plexus_login::dev_login::DevLogin<crate::MengerAccess>;
}

/// IDENTITY-19: the login page and its routes, over menger's rules.
pub mod web_login {
    pub use plexus_login::web_login::*;
    pub type Login = plexus_login::web_login::Login<crate::MengerAccess>;
    pub type LoginConfig = plexus_login::web_login::LoginConfig<crate::MengerAccess>;
}

/// SCAFFOLD-9: the login wired in two calls (`main` runs on it), over
/// menger's rules.
pub mod wiring {
    pub use plexus_login::wiring::*;
    pub type Wired = plexus_login::wiring::Wired<crate::MengerAccess>;
}

pub mod shell;
#[cfg(all(unix, feature = "canvas-browser"))]
mod browser;
// V2-64: MCP discovery from a domain — the AI Catalog, the Server Card, llms.txt.
pub mod discovery;
// EDITOR-10: `GET /media/<hash>` — by kind, by range, or redirected to a signed address.
pub mod media_route;
/// NOTES-22: the public pages, and the picture of a public note's slot.
pub mod public;
pub mod preview;
// V2-31: the media service's allowance, answered by the quota service.
pub mod quota_allowance;

/// RUN-8: `--bind`'s address and the names a listener there answers to;
/// the builder binds it (TRANSPORT-7).
pub mod bind;

/// ACCESS-29: `menger.call` held to the calls one connection may have open,
/// and a connection idle with none closed.
pub mod calls;

/// ACCESS-77: one tab opened as a member — the upgrade's validator that
/// takes a view-as session from its tab's own cookie alone.
pub mod view_as;
/// ACCESS-77: the record of every call, written at the doors.
pub mod audit_calls;

/// DIST-3: the whole server started from code, without login or REST —
/// `LocalServer::start(LocalConfig)`.
pub mod local;

/// DIST-26: the binary's program — its flags and the server they start, as
/// either build (`cli::Build`): with login, or without (the default).
pub mod cli;
mod registered_users;

/// DIST-14: `menger start` with no flags — the local admin and its one-time links.
pub mod first_run;

/// DIST-21: `menger start` — the line that adds menger to an agent, `menger
/// mcp` (the bridge it runs, signed in with the local key) and the prompt.
pub mod start;

/// DIST-29: `menger start` in the background — the detached start, `menger stop`,
/// `menger status`, the server's log, and who a pid in `local.json` is.
pub mod background;

/// DIST-19: the UI bundle the binary carries, made live at start where
/// nobody else chose one.
pub mod embedded_ui;

/// NOTES-4: the bundle `notes`, kept from the first start; the ui store's
/// answer to whether a version holds a component.
pub mod notes_bundle;

/// The cache and its storage, re-exported from the activation crate so
/// `menger::store::SeedSpec` and friends keep their paths.
pub use menger_tickets_api::store;
pub use menger_tickets_api::{MembersActivation, MembersClient, OrgsActivation, SessionActivation, SessionClient, TicketsActivation, TicketsClient};

pub use builder::{
    build_rpc, build_rpc_login, build_rpc_offering, build_rpc_seeded, build_rpc_services, build_rpc_ui, build_rpc_ui_over, build_rpc_with, default_db_path, default_notes_db_path, default_media_blob_dir, default_media_db_path, media_blobs, sibling_db_path, DATA_DIR_DB_FILES,
    default_quota_db_path, default_ui_channel, default_ui_db_path, sessions_file, NotesSetup, MediaSetup, QuotaSetup, UiSetup, SESSIONS_FILE, SIGNED_IN_GRANTS,
    default_code_blob_dir, default_code_db_path, CodeSetup,
    default_logs_db_path, LogsSetup,
    default_shares_db_path, SharesSetup, default_study_db_path,
};
