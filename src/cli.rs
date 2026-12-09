//! DIST-26: the binary's whole program — its flags (`Args`), and the server
//! they start (`run`) — in the library, so that both builds of it are one
//! program and the tests can start either: `src/main.rs` is
//! `cli::main(Build::this())`, and `src/bin/menger-open.rs` (the tests' own,
//! `open-bin`) is `cli::main(Build::Open)`.
//!
//! **[`Build`]** says which menger this is. `Build::Login` (`--features
//! login`) is the menger of before: providers, a local admin who signs in by
//! a one-time link, the gate's anonymous view. `Build::Open` (the default
//! build: `cargo install menger`) has no login (owner, 2026-11-18): it serves
//! this machine alone, and a request that carries no credential is its local
//! admin — on the socket ([`crate::calls::rpc_module_as`]), on every page and
//! route of the shell ([`crate::shell::Who`]), and at `/mcp`
//! ([`crate::start::OpenUpstream`]); a credential that is presented is checked
//! as before. It refuses at start every flag that needs a login or a reach
//! beyond this machine ([`crate::first_run::open_mode`]), and the shell
//! refuses a browser's request from another site and one a proxy forwarded
//! ([`crate::shell::refuse_foreign`]).

use clap::{ArgMatches, CommandFactory, FromArgMatches, Parser, Subcommand};
// The paths below are the ones `main.rs` named, from outside the crate.
use crate as menger;
use menger::store::{SeedShape, SeedSpec, Store, Verdict};
use menger::login::{LoginButton, Provider};
use menger::wiring::{LoginOptions, Wiring};
use menger_tickets_api::access::Access;
use menger::first_run::{self, Mode};
use menger::{background, local, shell, start, MengerAccess};
use plexus_rpc::transport::{ConnectionQuotas, TransportServer};
use std::path::PathBuf;
use std::sync::Arc;

/// The log a started menger writes unless `RUST_LOG` says otherwise. ACCESS-77:
/// `plexus::audit` (every recorded call's gate record, traced by the audit
/// sink) is held to warnings, so it never fills `menger.log`;
/// `RUST_LOG=…,plexus::audit=info` turns it on.
pub const DEFAULT_LOG_FILTER: &str = "info,menger=debug,plexus::audit=warn";

// DIST-14: `menger --help` is short — what menger is and the flags a person
// uses; `--help-all` is everything, grouped by topic. User-facing text names
// no tickets: the ids live in these `//` comments.
const RUN: &str = "Run";
const SIGN_IN: &str = "Sign-in";
const LIMITS: &str = "Limits";
const MAINTENANCE: &str = "Maintenance and testing";

/// V2-54: the largest socket message by default — a UI bundle, base64, with room beside it. FRAME-75: 48 MiB,
/// since the ui service takes a bundle of up to 32 MiB (`BUNDLE_MAX`), which is 42.7 MiB as base64.
const MAX_MESSAGE_BYTES: usize = 48 << 20;

#[derive(Parser, Debug)]
#[command(name = "menger", version)]
#[command(about = "menger — a plan is a program whose leaves are prose. The tickets service.")]
#[command(long_about = None)]
#[command(disable_help_flag = true)]
#[command(after_help = "Start it with `menger start`: it runs in the background and prints a one-time sign-in link\n(`--open` opens it for you) and the line that adds menger to your agent. `menger login` prints\nanother link, `menger status` where it runs, `menger stop` stops it; `--foreground` keeps it in\nthis terminal. `menger --help-all` for every option.")]
#[command(after_long_help = "Start it with `menger start`: it runs in the background and prints a one-time sign-in link\n(`--open` opens it for you) and the line that adds menger to your agent. `menger login` prints\nanother link, `menger status` where it runs, `menger stop` stops it; `--foreground` keeps it in\nthis terminal.")]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,

    /// Print help (`--help-all` for every option)
    #[arg(short = 'h', long = "help", action = clap::ArgAction::HelpShort, global = true)]
    help: Option<bool>,

    /// Print every option, grouped by topic
    #[arg(long = "help-all", action = clap::ArgAction::HelpLong, global = true)]
    help_all: Option<bool>,

    // DIST-14: print the URL always; open it only when asked.
    /// Open menger in your browser once it is running
    #[arg(global = true, long, help_heading = RUN)]
    open: bool,

    // DIST-29: `menger` starts in the background; this keeps it in the
    // terminal, as every supervisor, launcher and test runs it.
    /// Run in this terminal until Ctrl-C, instead of in the background
    #[arg(global = true, long, env = "MENGER_FOREGROUND", action = clap::ArgAction::SetTrue, value_parser = clap::builder::FalseyValueParser::new(), help_heading = RUN)]
    foreground: bool,

    // DIST-29: added by a background start to the server it starts
    // (src/background.rs): write `local.json` whatever the mode, print no
    // banner and no link, open no browser, keep the log bounded.
    #[arg(global = true, long = "detached-child", hide = true)]
    detached_child: bool,

    // DIST-14: a port not given that is taken falls back to the next free
    // one, said; one given is bound or startup fails (prod names both).
    /// The WebSocket's port (default 4455, or the next free one)
    #[arg(global = true, short, long, value_name = "PORT", help_heading = RUN)]
    port: Option<u16>,

    /// The web app's port (default 4456, or the next free one)
    #[arg(global = true, long, value_name = "PORT", help_heading = RUN, hide_short_help = true)]
    shell_port: Option<u16>,

    // TRANSPORT-15 (V2-43): MCP through the mounted bridge
    // (plexus-transport-mcp) on the shell's origin (`<shell>/mcp`), behind the
    // same login — an agent's session or key proof is the Bearer.
    /// Serve no MCP endpoint (`/mcp` on the app's origin; none with --no-shell)
    #[arg(global = true, long, env = "MENGER_NO_MCP", action = clap::ArgAction::SetTrue, value_parser = clap::builder::FalseyValueParser::new(), help_heading = RUN, hide_short_help = true)]
    no_mcp: bool,

    /// An OAuth 2.1 authorization server that mints tokens for <public-url>/mcp
    ///
    /// Repeatable; in the env var, separated by `;`. Given, /mcp is a protected
    /// resource: a request without a token is answered 401 naming its RFC 9728
    /// metadata, so an MCP client signs in there. Without one, a request with
    /// no token is the anonymous caller (the auth door).
    #[arg(global = true, long = "mcp-authorization-server", env = "MENGER_MCP_AUTHORIZATION_SERVERS", value_name = "URL", value_delimiter = ';', help_heading = SIGN_IN, hide_short_help = true)]
    mcp_authorization_server: Vec<String>,

    // DIST-14: the data directory — the database (unless --db-path), the
    // local admin key and the one-time links.
    /// Where menger keeps its data (default ~/.local/share/menger)
    #[arg(long, env = "MENGER_DATA_DIR", value_name = "DIR", help_heading = RUN, global = true)]
    data_dir: Option<PathBuf>,

    /// The database file (default <data-dir>/local.db; a new file starts empty)
    #[arg(global = true, long, env = "MENGER_DB_PATH", value_name = "PATH", help_heading = RUN)]
    db_path: Option<PathBuf>,

    // UI-3: the ui service's own file, and who may sign a push.
    /// The ui service's file (default: ui.db beside the database file)
    #[arg(global = true, long, env = "MENGER_UI_DB_PATH", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    ui_db_path: Option<PathBuf>,

    // V2-24: the media service's own file.
    /// The media service's file — the images bodies show (default: media.db beside the database file)
    #[arg(global = true, long, env = "MENGER_MEDIA_DB_PATH", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    media_db_path: Option<PathBuf>,

    // EDITOR-10: where the media service's bytes live — one trait
    // (`menger_media::BlobStore`), chosen here.
    /// Where kept files' bytes live: disk (default), or s3 once it is built
    #[arg(global = true, long, env = "MENGER_MEDIA_STORE", value_name = "STORE", default_value = "disk", help_heading = RUN, hide_short_help = true)]
    media_store: String,

    /// The disk store's root — another disk or a network mount is fine (default: media/blobs beside the media file)
    #[arg(global = true, long, env = "MENGER_MEDIA_BLOB_DIR", value_name = "DIR", help_heading = RUN, hide_short_help = true)]
    media_blob_dir: Option<PathBuf>,

    /// The most one upload may be, in bytes (default: no cap but the uploader's allowance)
    #[arg(global = true, long, env = "MENGER_MEDIA_MAX_BYTES", value_name = "BYTES", help_heading = RUN, hide_short_help = true)]
    media_max_bytes: Option<u64>,

    /// For tests alone: an ip:port the server may read links from although it is not public (repeatable)
    #[arg(global = true, long = "media-fetch-allow", value_name = "IP:PORT", hide = true)]
    media_fetch_allow: Vec<std::net::SocketAddr>,

    // V2-29, NOTES-3: the notes service's own file.
    /// The notes service's file — the notes (default: notes.db beside the database file)
    #[arg(global = true, long, env = "MENGER_NOTES_DB_PATH", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    notes_db_path: Option<PathBuf>,

    // V2-31: the quota service's own file, and the plan a new one starts from.
    /// The quota service's file — every principal's usage and allowances (default: quota.db beside the database file)
    #[arg(global = true, long, env = "MENGER_QUOTA_DB_PATH", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    quota_db_path: Option<PathBuf>,

    /// The plan a new quota file starts from — its default caps, uploads at once, the box lines (JSON; default: the built-in free tier, free-1k)
    ///
    /// Read only into a fresh file; after that the file's own rows are the
    /// truth and `quota.set` moves them.
    #[arg(global = true, long, env = "MENGER_QUOTA_PLAN", value_name = "FILE", help_heading = RUN, hide_short_help = true)]
    quota_plan: Option<PathBuf>,

    // CODE-2: the code service's own file, its blobs, and its cap.
    /// The code service's file — the GitHub commits kept and their trees (default: code.db beside the database file)
    #[arg(global = true, long, env = "MENGER_CODE_DB_PATH", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    code_db_path: Option<PathBuf>,

    /// Where the code service keeps its files' bytes, by sha256 (default: code/blobs beside the code file)
    #[arg(global = true, long, env = "MENGER_CODE_BLOB_DIR", value_name = "DIR", help_heading = RUN, hide_short_help = true)]
    code_blob_dir: Option<PathBuf>,

    /// The most the code service keeps, in bytes; past it the commit read longest ago goes (default: 5 GiB)
    #[arg(global = true, long, env = "MENGER_CODE_MAX_BYTES", value_name = "BYTES", help_heading = RUN, hide_short_help = true)]
    code_max_bytes: Option<u64>,

    /// For tests alone: an ip:port standing in for github.com and codeload.github.com, read over http although it is not public
    #[arg(global = true, long = "code-github-at", value_name = "IP:PORT", hide = true)]
    code_github_at: Option<std::net::SocketAddr>,

    // LOGS-2: the logs service's own file.
    /// The logs service's file — every log's schema and its entries, a table a log (default: logs.db beside the database file)
    #[arg(global = true, long, env = "MENGER_LOGS_DB_PATH", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    logs_db_path: Option<PathBuf>,

    // NOTES-22: the shares service's own file, and the browser that draws previews.
    /// The shares service's file (default: shares.db beside the database file)
    #[arg(global = true, long, env = "MENGER_SHARES_DB_PATH", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    shares_db_path: Option<PathBuf>,

    /// The study service's file (default: study.db beside the database file)
    #[arg(global = true, long, env = "MENGER_STUDY_DB_PATH", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    study_db_path: Option<PathBuf>,

    /// A Chromium that draws the picture of a public note's slot (none: previews are words)
    #[arg(global = true, long, env = "MENGER_PREVIEW_BROWSER", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    preview_browser: Option<PathBuf>,

    /// Start that browser without its own sandbox (a container that allows it none)
    #[arg(global = true, long, env = "MENGER_PREVIEW_NO_SANDBOX", action = clap::ArgAction::SetTrue, value_parser = clap::builder::FalseyValueParser::new(), help_heading = RUN, hide_short_help = true)]
    preview_no_sandbox: bool,

    /// A public key (64 hex digits, Ed25519) a `ui.push` may be signed by
    ///
    /// Repeatable; in the env var, separated by `;`. With none, every push is
    /// refused (`no_signer`).
    #[arg(global = true, long = "ui-signer", env = "MENGER_UI_SIGNERS", value_name = "HEX", value_delimiter = ';', help_heading = RUN, hide_short_help = true)]
    ui_signer: Vec<String>,

    // UI-7: the compiler module a push recompiles every source in.
    /// The ui compiler module (dist/ui-compiler.wasm) every `ui.push` compiles its sources in
    ///
    /// Run in wasmtime with nothing linked, under fuel and a memory limit;
    /// a module that imports anything is refused at start. Without it, a
    /// push stores the bundle's trees as given and says `compiled: false`.
    #[arg(global = true, long = "ui-compiler", env = "MENGER_UI_COMPILER", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    ui_compiler: Option<PathBuf>,

    // NOTES-2: the module the ui service compiles svelte/1 in.
    /// The Svelte compiler module (svelte-compiler.wasm) the ui service compiles svelte/1 in: what `ui.author` takes, and each source of a push
    ///
    /// plexus-ui's own module (Svelte's compiler in QuickJS, built by its
    /// scripts/svelte-compiler-wasm.sh), run in wasmtime over memory alone;
    /// a file that is not that module is refused at start. The studio is
    /// served the same bytes. Without it, a svelte/1 source sent to
    /// `ui.author` is refused `no_compiler`, and a push's modules are taken
    /// as given.
    #[arg(global = true, long = "ui-svelte-compiler", env = "MENGER_UI_SVELTE_COMPILER", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    ui_svelte_compiler: Option<PathBuf>,

    // PKG-7: the one registry the ui service takes npm packages from.
    /// The npm registry the ui service takes packages from (https://registry.npmjs.org): what `ui packages add` fetches, and nothing else
    ///
    /// One origin, fixed at start: a package is fetched from it alone, no
    /// redirect followed, its tarball held to the sha512 the registry
    /// publishes, and its modules made in the Svelte compiler module
    /// (--ui-svelte-compiler, which this needs). A component `ui.author`
    /// compiles then imports it by name. Without it, or with `none`, every
    /// `ui packages add` is refused `no_registry`. An address that is not
    /// https (http is taken for this machine alone) is refused at start.
    #[arg(global = true, long = "ui-registry", env = "MENGER_UI_REGISTRY", value_name = "URL", help_heading = RUN, hide_short_help = true)]
    ui_registry: Option<String>,

    // SV-6: rhx is switched off; this turns it back on.
    /// Take rhx/1 components again: without it every `ui.push` and `ui.author` carrying one is refused `rhx_disabled`, naming it
    ///
    /// menger's UI is real Svelte (svelte/1, SV-4); the rhx compiler and the
    /// engine's interpreter are kept for a service that opts in.
    #[arg(global = true, long = "ui-allow-rhx", env = "MENGER_UI_ALLOW_RHX", action = clap::ArgAction::SetTrue, value_parser = clap::builder::FalseyValueParser::new(), help_heading = RUN, hide_short_help = true)]
    ui_allow_rhx: bool,

    /// The most a pushed or authored UI manifest may be, in bytes: without it there is no cap
    ///
    /// A manifest grows with the interface's components, about 330 bytes
    /// each; plexus-ui fixes no size (it fixed 64 KiB through 0.4.7).
    #[arg(global = true, long = "ui-manifest-max", env = "MENGER_UI_MANIFEST_MAX", value_name = "BYTES", help_heading = RUN, hide_short_help = true)]
    ui_manifest_max: Option<usize>,

    // STUDIO-3: the key the ui service signs an editor's authored version with.
    /// The ui service's author key: a file holding an Ed25519 seed `ui.author` signs an editor's version with
    ///
    /// Made at first start (64 hex digits, 0600) when the file is missing.
    /// Never a --ui-signer: it signs only what the service compiled itself.
    /// Without it, every `ui.author` is refused (`no_signer`).
    #[arg(global = true, long = "ui-author-key", env = "MENGER_UI_AUTHOR_KEY", value_name = "PATH", help_heading = RUN, hide_short_help = true)]
    ui_author_key: Option<PathBuf>,

    // UI-15: one component store for test and prod — the live pointer this
    // environment serves in a ui file two environments may share.
    /// The ui service's channel: the live pointer this environment serves and moves in its ui file (`live:<channel>`; `default` is the plain `live`)
    ///
    /// Default from --env: `test` is `test`, `prod` is `prod`, anything else
    /// `default`. Two mengers on one --ui-db-path, each on its own channel,
    /// are one component store: a push on test leaves prod's page as it was,
    /// and `ui promote --to prod --from test` moves prod's pointer onto the
    /// version test has live, with no second push (UI-15).
    #[arg(global = true, long = "ui-channel", env = "MENGER_UI_CHANNEL", value_name = "NAME", help_heading = RUN, hide_short_help = true)]
    ui_channel: Option<String>,

    // RUN-8: names stay ACCESS-25's: a specific address adds its own literal
    // (and the shell's origin at it may open the socket); any other name is
    // an --allowed-host (and an --allowed-origin).
    /// The address to listen on (default: this machine only)
    ///
    /// `0.0.0.0` / `::` for every address this machine has, or one of them
    /// (IPv6 with or without brackets). Beyond it, people need a way to sign in
    /// (--auth-provider) and an https --public-url.
    #[arg(global = true, long, env = "MENGER_BIND", default_value = "127.0.0.1", value_name = "ADDR", value_parser = menger::bind::parse_bind, help_heading = RUN, hide_short_help = true)]
    bind: std::net::IpAddr,

    // ACCESS-24: the REST bridge cannot carry an identity, and menger has no
    // open mode, so it is not served at all; `--no-rest` (and
    // `MENGER_NO_REST`) is accepted and changes nothing, so a launcher or an
    // env file that says it still starts.
    #[arg(
        global = true,
        long,
        env = "MENGER_NO_REST",
        action = clap::ArgAction::SetTrue,
        value_parser = clap::builder::FalseyValueParser::new(),
        hide = true
    )]
    no_rest: bool,

    // DIST-3: without it, the checkout's frontend/dist.
    /// Directory holding the web app's build (frontend/dist). A missing build
    /// shows a "frontend not built" page.
    #[arg(global = true, long, env = "MENGER_APP_DIST", value_name = "DIR", help_heading = RUN, hide_short_help = true)]
    app_dist: Option<PathBuf>,

    // MFE-23: the deploy env files set `MENGER_ENV`.
    /// The environment's name (`prod`, `test`, …). `test` titles the browser
    /// tab `menger.test`.
    #[arg(global = true, long, env = "MENGER_ENV", value_name = "NAME", help_heading = RUN, hide_short_help = true)]
    env: Option<String>,

    // ACCESS-24: stdio carries no credential — refused with the reason.
    #[arg(global = true, long, hide = true)]
    stdio: bool,

    /// Serve no web app, only the WebSocket
    #[arg(global = true, long, help_heading = RUN, hide_short_help = true)]
    no_shell: bool,

    // POLYGLOT-5 (V2-44): activations in other processes, mounted under a
    // name — `--child NAME=stdio:CMD | NAME=ws://…`, `--child-timeout`,
    // `--child-max-calls`, `--child-env`, `--child-key` (plexus-core's, so
    // every service spells them the same).
    #[command(flatten)]
    children: plexus_rpc::core::plexus::ChildArgs,

    // IDENTITY-14 / IDENTITY-42 / IDENTITY-30. ACCESS-24: menger has no open
    // mode; DIST-14: with none on loopback, the local admin signs in by a
    // one-time link. Login is always required (`--require-login` went).
    /// How people sign in, e.g. `workos=<client-id>` or `key` (repeatable)
    ///
    /// The specs: `workos=<client-id>`,
    /// `idp=<issuer>,<audience>`, `auth0=<domain>,<audience>[,<roles-claim>]`,
    /// `oidc:<name>=<issuer>,<audience>[,<roles-claim>]`,
    /// `nostr=<ws-url>[,…]`, or `key` (agents' Ed25519 keys, e.g. synapse's).
    /// With none, on this machine only, menger makes a local admin and prints
    /// a one-time sign-in link. In the env var, separated by `;`.
    #[arg(global = true, long = "auth-provider", env = "MENGER_AUTH_PROVIDERS", value_name = "SPEC", value_delimiter = ';', help_heading = SIGN_IN)]
    auth_provider: Vec<Provider>,

    // IDENTITY-21.
    /// A principal who is admin everywhere (repeatable; `key:<hex>`,
    /// `idp:<uuid>`, `oidc:<provider>/<sub>`, `nostr:<hex>`) — how the first
    /// admin exists. In the env var, separated by `;`.
    #[arg(global = true, long = "admin", env = "MENGER_ADMINS", value_name = "PRINCIPAL", value_delimiter = ';', help_heading = SIGN_IN, hide_short_help = true)]
    admin: Vec<String>,

    // IDENTITY-19. ACCESS-30: beyond loopback it is required and https.
    /// Where people reach menger, e.g. `https://tickets.example.com`
    ///
    /// Default http://127.0.0.1:<shell-port>. Reached beyond this machine it must be
    /// https, behind a proxy that terminates TLS; the provider's redirect URI
    /// is `<this>/login/callback`.
    #[arg(global = true, long, env = "MENGER_PUBLIC_URL", value_name = "URL", help_heading = SIGN_IN)]
    public_url: Option<String>,

    // IDENTITY-19.
    /// A button on the sign-in page (repeatable), `<Label>=<provider>[:<connection>]`,
    /// e.g. `Google=workos:GoogleOAuth`, `Apple=auth0:apple`. In the env var,
    /// separated by `;`.
    #[arg(global = true, long = "login-button", env = "MENGER_LOGIN_BUTTONS", value_name = "SPEC", value_delimiter = ';', help_heading = SIGN_IN, hide_short_help = true)]
    login_button: Vec<LoginButton>,

    // IDENTITY-30.
    /// An email field on the sign-in page, `<provider>[:<connection>]`, e.g.
    /// `workos:authkit`: the address goes to that provider. The password form
    /// then shows only at `/login?password`.
    #[arg(global = true, long, env = "MENGER_LOGIN_EMAIL", value_name = "SPEC", value_parser = parse_email, help_heading = SIGN_IN, hide_short_help = true)]
    login_email: Option<LoginButton>,

    // IDENTITY-19 / IDENTITY-30.
    /// The provider the sign-in page's password form goes to (default: the
    /// first OIDC provider that takes passwords; `none`: no form).
    #[arg(global = true, long, env = "MENGER_LOGIN_PASSWORD", value_name = "PROVIDER", help_heading = SIGN_IN, hide_short_help = true)]
    login_password: Option<String>,

    // IDENTITY-19.
    /// A "Forgot password?" link on the sign-in page.
    #[arg(global = true, long, env = "MENGER_LOGIN_FORGOT", value_name = "URL", help_heading = SIGN_IN, hide_short_help = true)]
    login_forgot: Option<String>,

    // AUTH-22. `memory` and `plexus-idp` only with `--env test`.
    /// Menger's own sign-in page over an identity backend:
    /// `workos:<client_…>[,social=google+github+apple][,sso=off][,key=@<file>]`
    /// (the API key from MENGER_WORKOS_API_KEY or the file, never the flag),
    /// `plexus-idp:<issuer>,<audience>` or `memory` (both for testing only).
    #[arg(global = true, long, env = "MENGER_IDENTITY", value_name = "SPEC", help_heading = SIGN_IN, hide_short_help = true)]
    identity: Option<plexus_login::backends::IdentitySpec>,

    // IDENTITY-45.
    /// A file holding the WorkOS API key (one line, 0600), or the key in
    /// MENGER_WORKOS_API_KEY (never a flag's value): a `workos=` provider's
    /// social buttons then complete on menger's own page.
    #[arg(global = true, long, env = "MENGER_WORKOS_API_KEY_FILE", value_name = "FILE", help_heading = SIGN_IN, hide_short_help = true)]
    workos_api_key_file: Option<std::path::PathBuf>,

    /// Include this WorkOS environment's registered users in the global admin directory.
    #[arg(long, env = "MENGER_WORKOS_DIRECTORY")]
    workos_directory: bool,

    // IDENTITY-29.
    /// Another origin whose pages may open the WebSocket (repeatable); the
    /// app's own always may.
    #[arg(global = true, long = "allowed-origin", env = "MENGER_ALLOWED_ORIGINS", value_name = "ORIGIN", value_delimiter = ';', help_heading = SIGN_IN, hide_short_help = true)]
    allowed_origin: Vec<String>,

    // APP-110.
    /// An origin whose pages may frame this server's (repeatable): on the
    /// test environment, the tracker's — `https://app.menger.sh` — so a
    /// ticket body can draw the live app. Default none: nothing frames it.
    /// In the env var, separated by `;`.
    #[arg(global = true, long = "frame-ancestor", env = "MENGER_FRAME_ANCESTORS", value_name = "ORIGIN", value_delimiter = ';', help_heading = SIGN_IN, hide_short_help = true)]
    frame_ancestor: Vec<String>,

    // APP-110.
    /// The origin of the test app this server's ticket bodies draw in device
    /// frames (`live` blocks), e.g. `https://app-test.menger.sh`. Default
    /// none: a `live` block says no test app is configured. The test server
    /// must name this one's origin with --frame-ancestor.
    #[arg(global = true, long = "live-origin", env = "MENGER_LIVE_ORIGIN", value_name = "ORIGIN", help_heading = SIGN_IN, hide_short_help = true)]
    live_origin: Option<String>,

    // ACCESS-25: DNS rebinding.
    /// Another `Host` menger answers to (repeatable; `host:port`, or `host`).
    /// `127.0.0.1`, `localhost` and --public-url's host always are; any other
    /// is refused. In the env var, separated by `;`.
    #[arg(global = true, long = "allowed-host", env = "MENGER_ALLOWED_HOSTS", value_name = "HOST", value_delimiter = ';', help_heading = SIGN_IN, hide_short_help = true)]
    allowed_host: Vec<String>,

    // AUTH-22 / TRANSPORT-7. AUTH-24 #2: with --identity and a --public-url
    // off loopback, one of the two is required.
    /// The proxy in front (CIDR or address, repeatable) whose X-Forwarded-For
    /// is believed for the client's IP, or `none`. In the env var, separated
    /// by `;`.
    #[arg(global = true, long = "trusted-proxy", env = "MENGER_TRUSTED_PROXIES", value_name = "CIDR|none", value_delimiter = ';', help_heading = SIGN_IN, hide_short_help = true)]
    trusted_proxy: Vec<String>,

    // AUTH-22.
    /// Another origin a sign-in may send the browser back to (repeatable).
    #[arg(global = true, long = "return-origin", env = "MENGER_RETURN_ORIGINS", value_name = "ORIGIN", value_delimiter = ';', help_heading = SIGN_IN, hide_short_help = true)]
    return_origin: Vec<String>,

    // IDENTITY-19.
    /// How long a sign-in lasts.
    #[arg(global = true, long, env = "MENGER_SESSION_HOURS", default_value = "12", value_name = "HOURS", help_heading = SIGN_IN, hide_short_help = true)]
    session_hours: i64,

    // ACCESS-29.
    /// A browser's sign-in ends after this long unused (0: only when it
    /// expires).
    #[arg(global = true, long, env = "MENGER_SESSION_IDLE_MINUTES", default_value_t = menger::sessions::IDLE_SECS_DEFAULT / 60, value_name = "MINUTES", help_heading = SIGN_IN, hide_short_help = true)]
    session_idle_minutes: i64,

    // IDENTITY-35 / IDENTITY-38: the dev sign-in, only with `--env test`.
    /// Testing only (with `--env test`): the sign-in page can send anyone's
    /// sign-in to this provider (plexus-idp's name), as any user.
    #[arg(global = true, long, env = "MENGER_DEV_LOGIN", value_name = "PROVIDER", requires_all = ["dev_password", "dev_idp_ws"], help_heading = MAINTENANCE, hide_short_help = true)]
    dev_login: Option<String>,

    /// Testing only: the password every dev user has at plexus-idp.
    #[arg(global = true, long, env = "MENGER_DEV_PASSWORD", value_name = "PASSWORD", hide_env_values = true, help_heading = MAINTENANCE, hide_short_help = true)]
    dev_password: Option<String>,

    /// Testing only: plexus-idp's socket, e.g. `ws://127.0.0.1:4480`.
    #[arg(global = true, long, env = "MENGER_DEV_IDP_WS", value_name = "URL", help_heading = MAINTENANCE, hide_short_help = true)]
    dev_idp_ws: Option<String>,

    /// Testing only: a seeded dev user (repeatable), `name=role@SCOPE[,…]`,
    /// e.g. `viewer=viewer@*`. In the env var, separated by `;`.
    #[arg(global = true, long = "dev-user", env = "MENGER_DEV_USERS", value_name = "SPEC", value_delimiter = ';', help_heading = MAINTENANCE, hide_short_help = true)]
    dev_user: Vec<menger::dev_login::DevUser>,

    // SCALE-28 (+ SCALE-32, FILTER-4, FILTER-13): read-only — changes nothing,
    // migrates nothing, serves nothing.
    /// Check the database's derived state against a scan of its tickets and
    /// exit: 0 consistent, 1 a difference, 2 unreadable. Changes nothing.
    #[arg(global = true, long, help_heading = MAINTENANCE, hide_short_help = true)]
    verify_derived: bool,

    // PERF-2.
    /// Seed N synthetic tickets before serving (into an empty database unless
    /// --seed-into-existing).
    #[arg(global = true, long, env = "MENGER_SEED_SYNTHETIC", value_name = "N", help_heading = MAINTENANCE, hide_short_help = true)]
    seed_synthetic: Option<usize>,

    /// The seed of --seed-synthetic: the same value, the same tickets.
    #[arg(global = true, long, env = "MENGER_SEED_VALUE", default_value = "1", value_name = "U64", help_heading = MAINTENANCE, hide_short_help = true)]
    seed_value: u64,

    // FILTER-13: flat is PERF-2's; nested FILTER-3 §6.5's tree.
    /// Where --seed-synthetic hangs its tickets: `flat` or `nested`.
    #[arg(global = true, long, env = "MENGER_SEED_SHAPE", default_value = "flat", value_name = "SHAPE", help_heading = MAINTENANCE, hide_short_help = true)]
    seed_shape: SeedShape,

    /// Let --seed-synthetic add to a database that already holds tickets.
    #[arg(
        global = true,
        long,
        env = "MENGER_SEED_INTO_EXISTING",
        action = clap::ArgAction::SetTrue,
        value_parser = clap::builder::FalseyValueParser::new(),
        help_heading = MAINTENANCE,
        hide_short_help = true
    )]
    seed_into_existing: bool,

    // MENGER-15: bodies are not cached (SCALE-14); above ~9 MB the
    // WebSocket's own 10 MB request limit refuses first.
    /// The longest ticket body stored, in bytes (default 8 MiB).
    #[arg(global = true, long, env = "MENGER_MAX_BODY_BYTES", value_name = "BYTES", default_value_t = menger_tickets_api::store::BODY_MAX_DEFAULT, help_heading = LIMITS, hide_short_help = true)]
    max_body_bytes: usize,

    // ACCESS-29.
    /// Calls one connection may have open at once.
    #[arg(global = true, long, env = "MENGER_MAX_CALLS_PER_CONNECTION", default_value_t = menger::calls::CALLS_PER_CONNECTION, value_name = "N", help_heading = LIMITS, hide_short_help = true)]
    max_calls_per_connection: usize,

    /// V2-54: the largest message one socket takes, in bytes (default 48 MiB, FRAME-75). A UI bundle is pushed in one
    /// message, base64; plexus-transport's own default, 10 MiB, dropped a 7.9 MB bundle with no answer.
    #[arg(global = true, long, env = "MENGER_MAX_MESSAGE_BYTES", default_value_t = MAX_MESSAGE_BYTES, value_name = "BYTES", help_heading = LIMITS, hide_short_help = true)]
    max_message_bytes: usize,

    /// Close a connection with no call open for this long (0: never).
    #[arg(global = true, long, env = "MENGER_IDLE_TIMEOUT_SECS", default_value_t = menger::calls::IDLE_SECS, value_name = "SECS", help_heading = LIMITS, hide_short_help = true)]
    idle_timeout_secs: u64,

    // V2-31: the owner's free tier — about 20 writes a second sustained.
    /// Writes one principal may make a second, sustained; twice that at once (0: no limit)
    #[arg(global = true, long, env = "MENGER_MAX_WRITES_PER_SECOND", default_value_t = menger::calls::WRITES_PER_SECOND, value_name = "N", help_heading = LIMITS, hide_short_help = true)]
    max_writes_per_second: u32,

    // ACCESS-77: the record of every call (`audit.db` beside the database).
    /// Days a read's record of a call is kept; a write's, and a view's, are kept for good
    #[arg(global = true, long, env = "MENGER_AUDIT_RETENTION_DAYS", default_value_t = menger_tickets_api::audit::RETENTION_DAYS_DEFAULT, value_name = "DAYS", help_heading = LIMITS, hide_short_help = true)]
    audit_retention_days: u64,

    // ACCESS-29 (AUTH-12's quotas).
    /// Connections open in all.
    #[arg(global = true, long, env = "MENGER_MAX_CONNECTIONS", default_value_t = ConnectionQuotas::default().max_connections, value_name = "N", help_heading = LIMITS, hide_short_help = true)]
    max_connections: u32,

    /// Connections from one IP address (behind a proxy, the client's when it
    /// is a --trusted-proxy).
    #[arg(global = true, long, env = "MENGER_MAX_CONNECTIONS_PER_IP", default_value_t = ConnectionQuotas::default().max_per_ip, value_name = "N", help_heading = LIMITS, hide_short_help = true)]
    max_connections_per_ip: u32,

    /// Connections one signed-in person holds (an agent's key: --max-connections-per-agent; an admin of *: no limit)
    // V2-31: 4, the owner's free tier — enforced by menger's call layer
    // (src/calls.rs), which splits it by principal; the transport's own
    // per-principal quota is handed no limit.
    #[arg(global = true, long, env = "MENGER_MAX_CONNECTIONS_PER_PRINCIPAL", default_value_t = menger::calls::CONNECTIONS_PER_PRINCIPAL, value_name = "N", help_heading = LIMITS, hide_short_help = true)]
    max_connections_per_principal: u32,

    // V2-31: agents' keys share sessions (several agents as `builder`).
    /// Connections one agent's key (a key: principal) holds
    #[arg(global = true, long, env = "MENGER_MAX_CONNECTIONS_PER_AGENT", default_value_t = menger::calls::CONNECTIONS_PER_AGENT, value_name = "N", help_heading = LIMITS, hide_short_help = true)]
    max_connections_per_agent: u32,

    /// Connections that prove no one, in all (held below --max-connections).
    #[arg(global = true, long, env = "MENGER_MAX_ANONYMOUS_CONNECTIONS", default_value_t = ConnectionQuotas::default().max_anonymous, value_name = "N", help_heading = LIMITS, hide_short_help = true)]
    max_anonymous_connections: u32,

    /// Anonymous connections from one IP address.
    #[arg(global = true, long, env = "MENGER_MAX_ANONYMOUS_CONNECTIONS_PER_IP", default_value_t = ConnectionQuotas::default().max_anonymous_per_ip, value_name = "N", help_heading = LIMITS, hide_short_help = true)]
    max_anonymous_connections_per_ip: u32,
}

#[derive(Subcommand, Debug)]
enum Command {
    // DIST-21: the server — every flag is global, so it is taken before or
    // after the word. DIST-29: the only way the binary starts one.
    // DIST-29: in the background, unless --foreground.
    /// Start menger in the background on this machine (`--foreground`: in this terminal)
    Start,
    // DIST-29: SIGTERM to the server running on --data-dir, never to a pid
    // that is not its menger (src/background.rs).
    /// Stop the menger running in the background here
    Stop,
    // DIST-29.
    /// Say whether menger runs here, and where (exit 1 when it does not)
    Status,
    // DIST-21: plexus-transport-mcp's bridge on stdio, its upstream the local
    // menger's WebSocket as the local admin (src/start.rs).
    /// Serve menger's tools to an agent over stdin and stdout (MCP), signed in with this machine's local key
    Mcp {
        /// Print the command that adds menger to Claude Code, and exit
        #[arg(long)]
        print: bool,
    },
    // DIST-14: against the server running on --data-dir (its `local.json`).
    /// Print a new one-time sign-in link for the menger running here
    Login {
        // DIST-17.
        /// Print the line an agent runs to sign in with the local key, not a link
        #[arg(long)]
        agent: bool,
    },
}

/// DIST-26: which menger this is — the build's, decided once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Build {
    /// The default build: no login, this machine alone, a request with no
    /// credential the local admin.
    Open,
    /// `--features login`: providers, one-time links, the anonymous view.
    Login,
}

impl Build {
    /// This build's: `Login` with the `login` feature, else `Open`.
    pub const fn this() -> Build {
        if cfg!(feature = "login") {
            Build::Login
        } else {
            Build::Open
        }
    }

    /// Whether this menger signs people in.
    pub const fn has_login(self) -> bool {
        matches!(self, Build::Login)
    }
}

/// DIST-26: the one command that gives a menger with login.
pub const WITH_LOGIN: &str = "cargo install menger --features login";

/// DIST-26: the flags a menger without login refuses (and hides): each names
/// a provider, a sign-in, or a reach beyond this machine. `--bind` and
/// `--public-url` are hidden too, and refused only beyond loopback
/// ([`first_run::open_mode`]).
pub const LOGIN_FLAGS: &[&str] = &[
    "auth_provider",
    "identity",
    "dev_login",
    "dev_password",
    "dev_idp_ws",
    "dev_user",
    "login_button",
    "login_email",
    "login_password",
    "login_forgot",
    "workos_api_key_file",
    "workos_directory",
    "mcp_authorization_server",
    "allowed_origin",
    "allowed_host",
    "trusted_proxy",
    "return_origin",
    "frame_ancestor",
    "live_origin",
    "session_hours",
    "session_idle_minutes",
];

/// The flags `--help` and `--help-all` of `build` show — `Args` as it is
/// with login; without, every [`LOGIN_FLAGS`] flag hidden, `--bind` and
/// `--public-url` with them, and the words a person reads say this build's way in.
pub fn command(build: Build) -> clap::Command {
    // DIST-29: every flag is global — the flattened ones too (plexus-core's
    // `--child …`) — so each is taken after `start`, the one word that
    // starts a server.
    let cmd = Args::command().mut_args(|a| a.global(true));
    if build.has_login() {
        return cmd;
    }
    let cmd = LOGIN_FLAGS.iter().chain(&["bind", "public_url"]).fold(cmd, |cmd, id| cmd.mut_arg(*id, |a| a.hide(true)));
    let after = "Start it with `menger start`: it runs in the background; open the address it prints. It has no\nlogin: anyone on this machine reaches it as its admin, and nothing else does. Agents add it by URL\n(the `mcp:` line). `menger status` says where it runs, `menger stop` stops it; `--foreground`\nkeeps it in this terminal.";
    cmd.version(OPEN_VERSION)
        .about("menger — a plan is a program whose leaves are prose. The tickets service, on this machine, with no login.")
        .after_help(format!("{after}\n`menger --help-all` for every option. With login: `{WITH_LOGIN}`."))
        .after_long_help(format!("{after}\nWith login (providers, beyond this machine): `{WITH_LOGIN}`."))
        .mut_subcommand("login", |c| c.about("Print the address of the menger running here (this build has no sign-in)"))
        .mut_subcommand("mcp", |c| c.about("Serve menger's tools to an agent over stdin and stdout (MCP), as this machine's local admin"))
}

/// DIST-26: `menger --version` without login says so.
pub const OPEN_VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), " (no login: this machine only)");

/// DIST-26: the program, as `build` — `argv` parsed (help and a bad flag
/// exit as clap does), run, and a refusal said plainly on stderr with exit 1.
pub async fn main(build: Build) {
    // DIST-29: bare `menger` is `menger --help` — clap's own, so the two are
    // one text, and its exit 0.
    let matches = match bare(std::env::args_os().collect()) {
        Some(help) => command(build).get_matches_from(help),
        None => command(build).get_matches(),
    };
    let args = Args::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    // DIST-29: a background start starts this program again with these.
    let argv: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    // DIST-14: refusals are said plainly, on stderr, and exit 1 — no
    // `Error:` debug dump.
    if let Err(e) = run(build, args, &matches, argv, false).await {
        eprintln!("menger: {e:#}");
        std::process::exit(1);
    }
}

/// DIST-26: the program as `build` on `argv` (its first word the program's
/// name), in this process — what [`main`] runs, for a host or a test. Help
/// and a bad flag are an error here, not an exit. DIST-29: the server runs
/// in this process, as `--foreground` runs it: a host is not started again.
pub async fn run_from<I, T>(build: Build, argv: I) -> anyhow::Result<()>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let argv: Vec<std::ffi::OsString> = argv.into_iter().map(Into::into).collect();
    let matches = command(build).try_get_matches_from(bare(argv.clone()).unwrap_or_else(|| argv.clone()))?;
    let args = Args::from_arg_matches(&matches)?;
    run(build, args, &matches, argv.into_iter().skip(1).collect(), true).await
}

/// DIST-29: `argv` (its program's name first) with `--help` added when it
/// is the bare word — no argument at all.
fn bare(argv: Vec<std::ffi::OsString>) -> Option<Vec<std::ffi::OsString>> {
    (argv.len() <= 1).then(|| argv.into_iter().take(1).chain([std::ffi::OsString::from("--help")]).collect())
}

/// DIST-26: the [`LOGIN_FLAGS`] given — on the command line or in the
/// environment — by their long names.
fn login_flags_given(matches: &ArgMatches) -> Vec<String> {
    use clap::parser::ValueSource;
    LOGIN_FLAGS
        .iter()
        .filter(|id| matches!(matches.value_source(id), Some(ValueSource::CommandLine | ValueSource::EnvVariable)))
        .map(|id| format!("--{}", id.replace('_', "-")))
        .collect()
}

/// `argv`: the program's arguments (without its name), so a background
/// start can start it again; `in_process` from [`run_from`], which serves in
/// this process.
async fn run(build: Build, args: Args, matches: &ArgMatches, argv: Vec<std::ffi::OsString>, in_process: bool) -> anyhow::Result<()> {
    // DIST-29 (owner, 2026-11-20: "just `menger` is equal to `menger --help`
    // and to start requires `menger start`"): the bare word is the help, and
    // starts nothing; flags with no command are a start written the old way
    // — refused, naming the line with `start`, exit 2, so a launcher written
    // for the binary of before fails where it is read. `--verify-derived`
    // serves nothing, and is a check, not a start: it runs as before.
    if args.command.is_none() && !args.verify_derived {
        if argv.is_empty() {
            command(build).print_help()?;
            std::process::exit(0);
        }
        let called = std::env::current_exe().map(|exe| start::called_as(&exe, std::env::var_os("PATH").as_deref())).unwrap_or_else(|_| "menger".into());
        let line: Vec<String> = [called, "start".into()].into_iter().chain(argv.iter().map(|a| a.to_string_lossy().into_owned())).collect();
        eprintln!("menger: nothing was started — a server is started with `menger start`:\n  {}", start::shell_line(&line));
        std::process::exit(2);
    }
    let data_dir = args.data_dir.clone().unwrap_or_else(first_run::default_data_dir);
    // DIST-21: the command that adds this menger to an agent — the bridge,
    // called as this binary is found, on this data directory.
    let menger_name = std::env::current_exe().map(|exe| start::called_as(&exe, std::env::var_os("PATH").as_deref())).unwrap_or_else(|_| "menger".into());
    let mcp_argv = start::mcp_argv(&menger_name, start::named_data_dir(&data_dir).as_deref());
    // DIST-21: `menger mcp` — MCP on stdio; stdout is the protocol's alone.
    if let Some(Command::Mcp { print }) = args.command {
        if print {
            println!("{}", start::shell_line(&mcp_argv));
            return Ok(());
        }
        let filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "error".into());
        tracing_subscriber::fmt().with_env_filter(filter).with_writer(std::io::stderr).init();
        return start::serve_mcp(&data_dir).await;
    }
    // DIST-14: `menger login` — a fresh link for the server running here.
    // DIST-26: without login, there is nothing to sign in to: the address.
    if let Some(Command::Login { .. }) = args.command {
        if !build.has_login() {
            let url = first_run::open_address(&data_dir).map_err(anyhow::Error::msg)?;
            println!("This menger has no login: there is nothing to sign in to. Open {url}");
            if args.open && !plexus_login::browser::open(&url) {
                println!("  (no browser to open here: open it yourself)");
            }
            return Ok(());
        }
    }
    if let Some(Command::Login { agent }) = args.command {
        // DIST-17: `--agent` prints the line an agent signs in with.
        if agent {
            println!("{}", first_run::login_agent(&data_dir).map_err(anyhow::Error::msg)?);
            return Ok(());
        }
        let link = first_run::login(&data_dir).map_err(anyhow::Error::msg)?;
        println!("{link}");
        println!("  (one-time, 10 minutes)");
        if args.open && !plexus_login::browser::open(&link) {
            println!("  (no browser to open here: open the link yourself)");
        }
        return Ok(());
    }
    // DIST-29: `menger stop` and `menger status`, on the server running on
    // --data-dir (src/background.rs).
    if let Some(Command::Stop) = args.command {
        std::process::exit(background::stop(&data_dir));
    }
    if let Some(Command::Status) = args.command {
        std::process::exit(background::status(&data_dir, &menger_name)?);
    }
    // ACCESS-24: no open mode. DIST-14: with no provider, on loopback, the
    // local admin and its one-time links; beyond it, a refusal naming the
    // flag to add.
    // DIST-26: without login, every flag that needs one, or a reach beyond
    // this machine, is refused here — before anything is opened or bound.
    let mode = match build {
        Build::Login => first_run::mode(&args.auth_provider, args.identity.is_some(), args.stdio, args.bind, args.public_url.as_deref()),
        Build::Open => first_run::open_mode(&login_flags_given(matches), args.stdio, args.bind, args.public_url.as_deref()),
    }
    .map_err(anyhow::Error::msg)?;

    // DIST-29: `menger start` starts the server in the
    // background — after the refusals above, so their words and code are
    // the ones of before — unless --foreground (a supervisor, a test, a
    // person who wants the terminal), or this is the server so started, or
    // a check that serves nothing (--verify-derived).
    if !in_process && !args.foreground && !args.detached_child && !args.verify_derived {
        return start_in_background(&args, &data_dir, &menger_name, argv).await;
    }

    // DIST-14: a first run's terminal shows the banner, not the log; RUST_LOG
    // says otherwise.
    let quiet = mode != Mode::Providers && !args.verify_derived;
    let filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| if quiet { "error".into() } else { DEFAULT_LOG_FILTER.into() });
    // DIST-26: `try_init` — a host or a test may run the program twice in one process.
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init();

    // DIST-14: the default database is the data directory's `local.db`, never
    // prod's tickets.db (prod, test and the image name theirs).
    let db_path = args.db_path.clone().unwrap_or_else(|| data_dir.join(first_run::DB_FILE));
    if args.verify_derived {
        std::process::exit(verify_derived(db_path).await);
    }
    // DIST-14: the local admin — its key made on the first start — and the
    // `key` provider, so synapse signs in with that key too.
    let mut providers = args.auth_provider.clone();
    let mut admins = args.admin.clone();
    // DIST-26: without login, the local admin is every caller who presents
    // no credential — `open`, the one place that answer lives.
    let mut open: Option<plexus_rpc::core::plexus::AuthContext> = None;
    let once = match mode {
        Mode::Providers => None,
        Mode::Local => {
            let principal = first_run::local_admin(&data_dir)?;
            providers.push("key".parse().map_err(anyhow::Error::msg)?);
            admins.push(principal.clone());
            Some(Arc::new(first_run::OnceLinks::new(&data_dir, principal)))
        }
        // DIST-26: the same key, and `key` still checks a proof or a session
        // presented (`menger mcp`'s, synapse's) — but no link: nothing to sign in to.
        Mode::Open => {
            let principal = first_run::local_admin(&data_dir)?;
            providers.push("key".parse().map_err(anyhow::Error::msg)?);
            admins.push(principal.clone());
            open = Some(first_run::local_admin_context(&principal));
            None
        }
    };
    // DIST-14: ports not given fall back to the next free one, said.
    let (ws_port, ws_moved) = first_run::pick_port(args.bind, args.port, 4455, &[])?;
    let (shell_port, shell_moved) = first_run::pick_port(args.bind, args.shell_port, 4456, &[ws_port])?;
    // DIST-29: a WebSocket port that is taken is said before anything opens
    // — the transport binds it only once serving, and the check below that
    // the socket answers would have been answered by whoever holds it.
    ws_free(args.bind, ws_port)?;
    let moved: Vec<String> = [(ws_moved, "WebSocket", 4455, ws_port), (shell_moved, "app", 4456, shell_port)]
        .into_iter()
        .filter(|m| m.0)
        .map(|(_, what, from, to)| format!("port {from} was taken: the {what} is on {to}"))
        .collect();

    let seed = args.seed_synthetic.map(|count| SeedSpec {
        count,
        seed: args.seed_value,
        into_existing: args.seed_into_existing,
    });
    // IDENTITY-14: the login boundary is settled before anything opens, so
    // a bad --auth-provider stops startup rather than serving without it.
    // SCAFFOLD-9: plexus-login wires it from the flags — the providers'
    // adapters (IDENTITY-42: a key proof names this socket), the session
    // table (IDENTITY-38: its cookie named for this shell, so prod and test
    // on one host keep apart), the page, the gate and the auth backend.
    // ACCESS-25: each listener answers only its own names — RUN-8: and a
    // specific --bind address by its literal.
    let hosts = |port| {
        let mut extra = args.allowed_host.clone();
        extra.extend(menger::bind::bind_hosts(args.bind, port));
        local::listener_hosts(port, args.public_url.as_deref(), &extra)
    };
    // KEEL-48 (plexus-login 0.5): `--trusted-proxy`, parsed once — the
    // page's and, through `apply`, the socket's.
    let trusted_proxies = plexus_rpc::transport::TrustedProxies::parse(&args.trusted_proxy).map_err(anyhow::Error::msg)?;
    let wiring = Wiring::new(LoginOptions {
        providers,
        // KEEL-48 (plexus-login 0.5): the socket's names — `apply` names them
        // to the transport (with the loopback and public URL's own), and
        // replaces any list set on the builder before it.
        allowed_hosts: hosts(ws_port),
        buttons: args.login_button.clone(),
        email: args.login_email.clone(),
        password: args.login_password.clone(),
        forgot: args.login_forgot.clone(),
        public_url: args.public_url.clone(),
        // RUN-8: the shell's pages at a specific bound address may open the socket.
        allowed_origins: args.allowed_origin.iter().cloned().chain(menger::bind::bind_origin(args.bind, shell_port)).collect(),
        // AUTH-25 N9 / RUN-8: a shell off loopback names its proxy.
        shell_loopback: args.bind.is_loopback(),
        session_ttl_secs: args.session_hours * 3600,
        session_idle_secs: args.session_idle_minutes * 60,
        // FRAME-21: kept beside the database, so a restart signs no one out.
        sessions_file: Some(menger::sessions_file(&db_path)),
        // DIST-26: without login, no page needs a session, and there is no sign-in page.
        require: build.has_login(),
        page: !args.no_shell && build.has_login(),
        title: shell::tab_title(args.env.as_deref()),
        // APP-92: the sign-in page registers the app's service worker, so
        // the app downloads while the person signs in.
        service_worker: Some(shell::SERVICE_WORKER),
        names: menger::login_names(),
        identity: args.identity.as_ref().map(|s| s.build(menger::login_access::BRANDING.app)).transpose()?,
        trusted_proxies,
        return_origins: args.return_origin.clone(),
        // AUTH-24 #8: `memory` and `plexus-idp` sign people in only where
        // the dev sign-in may (IDENTITY-38: `--env test`).
        allow_development_backends: dev_login_allowed(args.env.as_deref()),
        // IDENTITY-45: the WorkOS key, when the box holds it.
        workos_key: match &args.identity {
            Some(_) if args.workos_api_key_file.is_some() => anyhow::bail!("--workos-api-key-file is for the workos= --auth-provider's buttons; --identity names its own key (key=@<file>)"),
            Some(_) => None,
            None => plexus_login::backends::workos::ApiKey::from_env_or_file(menger::login_access::BRANDING.app, args.workos_api_key_file.as_deref()).map_err(anyhow::Error::msg)?,
        },
        // DIST-14: the one-time links, on loopback alone (`mode` refused the rest).
        once: once.clone().map(|o| o as Arc<dyn plexus_login::once::OnceLinks>),
        ..LoginOptions::new(menger::login_access::BRANDING, ws_port, shell_port)
    })?;
    // ACCESS-30: beyond loopback, a sign-in is made over https — the public
    // URL says where, and the cookies, the redirect URI and the app's socket
    // follow it. An http URL on the LAN is served, and said.
    match menger::bind::check_public_url(args.bind, args.public_url.as_deref(), wiring.login_on()) {
        Err(why) => anyhow::bail!(why),
        Ok(Some(warning)) => tracing::warn!("{warning}"),
        Ok(None) => {}
    }
    let https = args.public_url.as_deref().is_some_and(|u| u.starts_with("https://"));
    if https && args.trusted_proxy.is_empty() {
        tracing::warn!(
            "--public-url is https, so a proxy is in front, but no --trusted-proxy names it: \
             every client is counted as the proxy's address (quotas, throttles)"
        );
    }
    if args.no_rest {
        tracing::debug!("--no-rest: there is no REST bridge to turn off (ACCESS-24)");
    }
    // IDENTITY-19: the rule every method asks. IDENTITY-42: session.login
    // mints its tokens in the login's own table.
    let table = menger::session_table(wiring.sessions());
    let access = Access::with_login(table.clone(), admins.clone()).minting(table);
    // ACCESS-77: without login every tab is the local admin: no view as a member.
    let access = if wiring.login_on() { access } else { access.without_view_as() };
    // IDENTITY-35: the dev sign-in is the test environment's, never prod's.
    // IDENTITY-38: allowed only where named for it, `--env test` — not
    // refused only where named prod, so an unnamed server is not open.
    let dev = match &args.dev_login {
        None => None,
        Some(_) if !dev_login_allowed(args.env.as_deref()) => {
            anyhow::bail!("--dev-login needs --env test: it lets anyone be anyone, and is the test environment's alone")
        }
        Some(provider) => {
            tracing::warn!("dev sign-in on through {provider}: anyone who reaches the login page can be anyone");
            Some(menger::dev_login::DevLogin {
                provider: provider.clone(),
                password: args.dev_password.clone().expect("clap requires it"),
                idp_ws: args.dev_idp_ws.clone().expect("clap requires it"),
                users: args.dev_user.clone(),
            })
        }
    };
    // AUTH-7: the protocol's auth — the gate and the `auth` activation —
    // over menger's sessions, login page and members; RFC 9728's metadata
    // names the OIDC issuers a client can sign in at.
    let wired = wiring.finish(MengerAccess(access.clone()), dev)?;
    let offers = wired.offered().map(menger::offer).collect();
    let metadata = wired.metadata_url();
    // UI-3: the ui service's file (beside the tickets file unless named) and
    // its signers, shared by the `ui` activation and the shell's `/app/*`.
    let ui_db_path = args.ui_db_path.clone().unwrap_or_else(|| menger::default_ui_db_path(&db_path));
    if ui_db_path == db_path {
        anyhow::bail!("--ui-db-path {} is the database file: the ui service keeps a file of its own", ui_db_path.display());
    }
    // UI-15: on this environment's channel (--ui-channel, else --env's).
    let ui_channel = args.ui_channel.clone().unwrap_or_else(|| menger::default_ui_channel(args.env.as_deref()).to_string());
    let ui = menger::UiSetup::open_on(&ui_db_path, plexus_ui_service::Signers::parse(&args.ui_signer).map_err(anyhow::Error::msg)?, &ui_channel)?;
    // DIST-19: the bundle this binary carries, live where nobody else chose
    // one — before anything is served. A bundle the store refuses leaves the
    // placeholder, and is said even on a quiet terminal.
    if let Some(bundle) = menger::embedded_ui::BUNDLE {
        match menger::embedded_ui::seed(&ui.store, bundle) {
            Ok(seeded) => tracing::info!("ui:        {seeded}"),
            Err(e) => tracing::error!("the UI this binary carries was not made live: {e}"),
        }
    }
    // UI-7: refused at start when the module imports anything.
    let compiler = match &args.ui_compiler {
        Some(path) => Some(plexus_ui_service::Compiler::open(path).map_err(|e| anyhow::anyhow!("--ui-compiler {}: {e}", path.display()))?),
        None => None,
    };
    // STUDIO-2: the studio compiles in the same module, in the browser.
    let studio_module = match &args.ui_compiler {
        Some(path) => Some(std::fs::read(path).map_err(|e| anyhow::anyhow!("--ui-compiler {}: {e}", path.display()))?),
        None => None,
    };
    // NOTES-2: the Svelte compiler module — refused at start when it is not
    // plexus-ui's; the studio is served the same bytes.
    let (svelte, studio_svelte) = match &args.ui_svelte_compiler {
        Some(path) => {
            let bytes = std::fs::read(path).map_err(|e| anyhow::anyhow!("--ui-svelte-compiler {}: {e}", path.display()))?;
            let svelte = plexus_ui_service::SvelteCompiler::new(&bytes).map_err(|e| anyhow::anyhow!("--ui-svelte-compiler {}: {e}", path.display()))?;
            tracing::info!("ui svelte: {} ({} bytes)", path.display(), bytes.len());
            (Some(svelte), Some(bytes))
        }
        None => (None, None),
    };
    // PKG-7: the registry packages are fetched from, refused at start when
    // it is no registry's address or nothing here could make a package.
    let registry = args.ui_registry.as_deref().map(str::trim).filter(|r| !r.is_empty() && !r.eq_ignore_ascii_case("none")).map(str::to_string);
    if let Some(r) = &registry {
        plexus_ui_service::packages::Registry::new(r).map_err(|e| anyhow::anyhow!("--ui-registry: {e}"))?;
        if svelte.is_none() {
            anyhow::bail!("--ui-registry {r} needs --ui-svelte-compiler: a package's modules are made in that module");
        }
        tracing::info!("ui packages: from {r}");
    }
    let ui = ui.compiling(compiler).svelte_compiling(svelte).allowing_rhx(args.ui_allow_rhx).manifest_max(args.ui_manifest_max).registry(registry);
    // STUDIO-3: the author key, made at first start when its file is missing.
    let author = match &args.ui_author_key {
        Some(path) => {
            let key = plexus_ui_service::AuthorKey::open_or_create(path).map_err(|e| anyhow::anyhow!("--ui-author-key {e}"))?;
            // STUDIO-3's review: the author key signs only what the service
            // compiled itself; as a --ui-signer it would sign any push.
            if args.ui_signer.iter().any(|s| s.trim().eq_ignore_ascii_case(&key.public_hex())) {
                anyhow::bail!("--ui-author-key {}: its public key {} is also a --ui-signer — the author key signs only what the ui service compiled itself; give the deploy a key of its own", path.display(), key.public_hex());
            }
            tracing::info!("ui author: {} ({})", key.public_hex(), path.display());
            Some(key)
        }
        None => None,
    };
    let ui = ui.authoring(author);
    let ui_store = ui.store.clone();
    // V2-24: the media service's file (beside the tickets file unless
    // named): never the tickets file, never the ui file.
    let media_db_path = args.media_db_path.clone().unwrap_or_else(|| menger::default_media_db_path(&db_path));
    if media_db_path == db_path || media_db_path == ui_db_path {
        anyhow::bail!("--media-db-path {} is the {} file: the media service keeps a file of its own", media_db_path.display(), if media_db_path == db_path { "database" } else { "ui service's" });
    }
    let blobs = menger::media_blobs(&args.media_store, args.media_blob_dir.as_deref(), &media_db_path)?;
    let media = menger::MediaSetup::open_with(&media_db_path, blobs)?.max_upload(args.media_max_bytes).fetch_allow(args.media_fetch_allow.clone());
    // V2-31: metered by the quota service — the route's egress too.
    let media = media.metered(access.meter());
    let media_serve = media.clone();
    // V2-29: the notes service's file (beside the tickets file unless named):
    // never the tickets, ui or media file. NOTES-3: unnamed, its `docs` twin moved to it first.
    let notes_db_path = match args.notes_db_path.clone() {
        Some(p) => p,
        None => menger::notes_move::beside(&db_path)?,
    };
    if let Some(whose) = [(&db_path, "database"), (&ui_db_path, "ui service's"), (&media_db_path, "media service's")].into_iter().find(|(p, _)| **p == notes_db_path).map(|(_, w)| w) {
        anyhow::bail!("--notes-db-path {} is the {whose} file: the notes service keeps a file of its own", notes_db_path.display());
    }
    let notes = menger::NotesSetup::open(&notes_db_path)?;
    // V2-31: the quota service's file (beside the tickets file unless
    // named): never another service's; a new one starts from the plan.
    let quota_db_path = args.quota_db_path.clone().unwrap_or_else(|| menger::default_quota_db_path(&db_path));
    if [&db_path, &ui_db_path, &media_db_path, &notes_db_path].contains(&&quota_db_path) {
        anyhow::bail!("--quota-db-path {} is another service's file: the quota service keeps a file of its own", quota_db_path.display());
    }
    let plan = match &args.quota_plan {
        Some(f) => menger_quota::Plan::parse(&std::fs::read_to_string(f).map_err(|e| anyhow::anyhow!("--quota-plan {}: {e}", f.display()))?).map_err(|e| anyhow::anyhow!("--quota-plan {}: {e}", f.display()))?,
        None => menger_quota::Plan::built_in(),
    };
    let quota = menger::QuotaSetup::open(&quota_db_path, &plan)?;
    // CODE-2: the code service's file (beside the tickets file unless
    // named): never another service's.
    let code_db_path = args.code_db_path.clone().unwrap_or_else(|| menger::default_code_db_path(&db_path));
    if [&db_path, &ui_db_path, &media_db_path, &notes_db_path, &quota_db_path].contains(&&code_db_path) {
        anyhow::bail!("--code-db-path {} is another service's file: the code service keeps a file of its own", code_db_path.display());
    }
    let code = menger::CodeSetup::open(&code_db_path, args.code_blob_dir.as_deref())?.max_bytes(args.code_max_bytes).github_at(args.code_github_at);
    // LOGS-2: the logs service's file (beside the tickets file unless
    // named): never another service's.
    let logs_db_path = args.logs_db_path.clone().unwrap_or_else(|| menger::default_logs_db_path(&db_path));
    if [&db_path, &ui_db_path, &media_db_path, &notes_db_path, &quota_db_path, &code_db_path].contains(&&logs_db_path) {
        anyhow::bail!("--logs-db-path {} is another service's file: the logs service keeps a file of its own", logs_db_path.display());
    }
    let logs = menger::LogsSetup::open(&logs_db_path)?;
    // NOTES-22: the shares service's file: never another service's.
    let shares_db_path = args.shares_db_path.clone().unwrap_or_else(|| menger::default_shares_db_path(&db_path));
    if [&db_path, &ui_db_path, &media_db_path, &notes_db_path, &quota_db_path, &code_db_path, &logs_db_path].contains(&&shares_db_path) {
        anyhow::bail!("--shares-db-path {} is another service's file: the shares service keeps a file of its own", shares_db_path.display());
    }
    let shares = menger::SharesSetup::open(&shares_db_path)?;
    let shares_serve = shares.clone();
    let study_db_path = args.study_db_path.clone().unwrap_or_else(|| menger::default_study_db_path(&db_path));
    if [&db_path, &ui_db_path, &media_db_path, &notes_db_path, &quota_db_path, &code_db_path, &logs_db_path, &shares_db_path].contains(&&study_db_path) {
        anyhow::bail!("--study-db-path {} is another service's file: the study service keeps a file of its own", study_db_path.display());
    }
    let study = crate::builder::open_study(&study_db_path)?;
    // POLYGLOT-5: each `--child` started (or dialed) and its schema asked
    // before anything is served; one that does not answer stops the start,
    // named, exit 2.
    let children = match args.children.connect_all("menger").await {
        Ok(c) => c,
        Err(e) => {
            eprintln!("menger: --child refused: {e}");
            std::process::exit(2);
        }
    };
    let directory_key = if args.workos_directory {
        Some(match std::env::var("MENGER_WORKOS_API_KEY").ok().filter(|v| !v.trim().is_empty()) {
            Some(key) => key,
            None => std::fs::read_to_string(args.workos_api_key_file.as_ref().ok_or_else(|| anyhow::anyhow!("WorkOS directory needs the configured WorkOS API key"))?)?,
        })
    } else { None };
    crate::builder::AUDIT_RETENTION_DAYS.store(args.audit_retention_days.max(1), std::sync::atomic::Ordering::Relaxed);
    let service = crate::builder::build_rpc_with_study(&db_path, seed, args.seed_shape, offers, access, wired.backend.clone(), metadata, args.max_body_bytes, ui, media, notes, quota, code, logs, shares, study, children, |store, access| {
        if let Some(key) = directory_key { crate::registered_users::start(store.clone(), key); }
        menger::TicketsActivation::with_access(store, access)
    })
    .await?;

    local::log_activations(&service);
    // STUDIO-2/6: who opens /studio/ is the framework's rule over the service's gate.
    let studio_may = service.gate().cloned().map(plexus_ui_service::routes::may_author);

    // DIST-3: the wiring shared with `menger::local` (the library's
    // no-login server) lives there; the flags' variations stay here.
    // ACCESS-29: `menger.call` held to the calls a connection may have open,
    // and a connection idle with none closed (menger::calls).
    let limits = menger::calls::CallLimits {
        writes_per_second: args.max_writes_per_second,
        // V2-31: the per-principal split — a person's, an agent key's, an admin's none.
        per_principal: args.max_connections_per_principal,
        per_agent: args.max_connections_per_agent,
        per_connection: args.max_calls_per_connection,
        idle: (args.idle_timeout_secs > 0).then(|| std::time::Duration::from_secs(args.idle_timeout_secs)),
    };
    // TRANSPORT-7: one builder for the WebSocket and the REST bridge, both
    // on --bind (RUN-8; the registry is told a specific address), with every
    // check it keeps — ACCESS-25's hosts, AUTH-12's quotas, IDENTITY-29's
    // origins, the login gate, RED-4's check at build.
    // The per-IP and anonymous-per-IP quotas count the client a
    // --trusted-proxy forwards; a forwarded header from any other peer is
    // ignored. ClientIp and SecureTransport read the same set — KEEL-48: the
    // one parsed above, handed to the transport by `wired.apply`, as are the
    // socket's names.
    // DIST-26: a connection that proves no one is the local admin without login.
    let unproved = open.clone();
    let mut builder = TransportServer::builder(service.clone(), move |service| menger::calls::rpc_module_as(service, limits, unproved.clone()))
        .bind(args.bind)
        .with_websocket(ws_port)
        .with_connection_quotas(ConnectionQuotas {
            max_connections: args.max_connections,
            max_per_ip: args.max_connections_per_ip,
            // V2-31: one number for every principal here — menger's call
            // layer makes the split (CallLimits above); this holds no limit.
            max_per_principal: u32::MAX,
            // DIST-26: without login the person's own connections present no
            // credential — every tab, synapse, each agent — so the transport
            // counts them as anonymous: held to the caps of connections in
            // all, not to the few a stranger at the door gets.
            max_anonymous: if open.is_some() { args.max_connections } else { args.max_anonymous_connections },
            max_anonymous_per_ip: if open.is_some() { args.max_connections_per_ip } else { args.max_anonymous_connections_per_ip },
            // BIDIR-8: the transport holds the calls a connection has open too.
            max_calls_per_connection: args.max_calls_per_connection,
        })
        // RPC-5 (PERF-20): --idle-timeout-secs reaches the socket that never
        // makes a call too — the transport closes it; menger's sweep keeps
        // the ones that did (src/calls.rs). Pings find a dead peer.
        .with_socket_limits(plexus_rpc::transport::SocketLimits { idle_timeout: limits.idle, max_message_size: args.max_message_bytes, ..Default::default() });
    tracing::info!("WebSocket: ws://{}", std::net::SocketAddr::new(args.bind, ws_port));
    // IDENTITY-29: only menger's own pages may open the socket from a
    // browser, login or not; synapse sends no Origin and is unaffected.
    // AUTH-6/AUTH-7: no credential → admitted into the anonymous view (only the auth door); a credential presented and
    // refused → 401 with RFC 6750's challenge (plexus-login's `apply`).
    builder = wired.apply(builder);
    // ACCESS-77: the upgrade's validator, a view-as tab's own cookie first
    // (menger::view_as); the MCP bridge takes the same, so no view reaches it.
    let validator = wired.gate.clone().map(|g| Arc::new(menger::view_as::ViewAsGate::new(g, wired.sessions.clone())) as Arc<dyn plexus_rpc::core::plexus::SessionValidator>);
    if let Some(v) = &validator {
        builder = builder.with_session_validator(v.clone());
    }
    let names: Vec<&str> = wired.providers.iter().map(|p| p.name()).collect();
    if open.is_some() {
        tracing::info!("Login:     none (built without it) — this machine only; a caller with no credential is the local admin");
    } else {
        tracing::info!("Login:     {} — anonymous callers see only the auth door", names.join(", "));
        // ACCESS-30: the one redirect URI a provider must list, derived.
        tracing::info!("Sign-in:   returns to {}/login/callback", wiring_public_url(&args.public_url, shell_port));
    }
    if let Some(spec) = &args.identity {
        tracing::info!("Sign-in:   our own page over {spec}");
    }
    // ACCESS-24: no REST bridge — it cannot carry an identity.
    if !args.no_shell {
        // NOTES-22: the public pages, and the picture of a public note's slot.
        let media_serve = menger::media_route::MediaServe { service: service.clone(), store: media_serve.store.clone(), allowance: media_serve.allowance.clone() };
        // NOTES-24: the app's own page, for a visitor: its stamps and its policy.
        let framing = shell::Framing {
            ancestors: args.frame_ancestor.iter().map(|o| shell::check_origin(o)).collect::<Result<_, _>>().map_err(|e| anyhow::anyhow!("--frame-ancestor: {e}"))?,
            live: args.live_origin.as_deref().map(shell::check_origin).transpose().map_err(|e| anyhow::anyhow!("--live-origin: {e}"))?,
        };
        let page = shell::app_shell_framed(args.env.as_deref(), shell::preferred_app(), &framing);
        let mut public = menger::public::router(menger::public::PublicServe {
            shares: shares_serve.store.clone(),
            seam: shares_serve.seam.clone(),
            media: media_serve.clone(),
            who: shell::Who { login: wired.login.clone(), open: open.clone() },
            origin: wiring_public_url(&args.public_url, shell_port),
            login: wired.login.is_some(),
            ui: ui_store.clone(),
            stamps: page.stamps_for(ws_port),
            csp: page.csp.clone(),
            ws_port,
        });
        if let Some(browser) = args.preview_browser.clone() {
            let previews = menger::preview::Previews::new(browser, args.preview_no_sandbox, shell_port, shares_serve.store.clone(), shares_serve.seam.clone(), ui_store.clone());
            public = public.merge(previews.router());
            tokio::spawn(previews.run());
        }
        let cfg = shell::ShellConfig {
            public: Some(public),
            port: shell_port,
            ws_port,
            // DIST-3: --app-dist given → that directory; else the
            // checkout's frontend/dist (v2: none; the UI is the ui service's,
            // DIST-19: the binary's own bundle seeded there at start).
            app: args.app_dist.clone().map(shell::AppSource::Dir).unwrap_or_else(shell::preferred_app),
            env: args.env.clone(),
            login: wired.login.clone(),
            // DIST-26: without login, who a request with no session is — and
            // the shell refuses another site's and a proxy's requests.
            open: open.clone(),
            allowed_hosts: hosts(shell_port),
            // ACCESS-30: reached over https — every answer says so (HSTS).
            https,
            // RUN-9: RFC 9728's document on the public origin, behind https.
            metadata: wired.metadata_route(),
            // APP-110: checked before anything opens, as the other origins are.
            // UI-3: `/app/` and `/app/<hash>/…` from the ui service's store.
            ui: Some(ui_store),
            // STUDIO-2: /studio/ for a session holding ui.author on * (the gate's answer).
            studio: Some(shell::Studio { may: std::sync::Arc::new(move |ctx| studio_may.as_ref().is_some_and(|may| may(ctx))), compiler: studio_module, svelte_compiler: studio_svelte }),
            // V2-24: /media/<hash> — the media service asked as the session.
            media: Some(media_serve),
            framing,
            // TRANSPORT-15 (V2-43): MCP through the mounted bridge on this
            // origin — the request's Bearer (an agent's session or key proof,
            // or a token an --auth-provider admits) names the caller to the
            // gate, as the WebSocket's upgrade does; no credential is the
            // anonymous view (the door). Every service registered is there:
            // tickets, members, orgs, ui, media, notes, quota, code, logs, shares, study, auth, session.
            // With --mcp-authorization-server, /mcp is an OAuth 2.1
            // protected resource and says so on a 401.
            mcp: (!args.no_mcp).then(|| {
                let public = wiring_public_url(&args.public_url, shell_port);
                let mut mcp = plexus_rpc::transport::McpConfig::at("/mcp");
                mcp.allowed_hosts = hosts(shell_port);
                if !args.mcp_authorization_server.is_empty() {
                    mcp.oauth = Some(plexus_rpc::transport::plexus_transport_mcp::OAuthConfig {
                        resource: format!("{public}/mcp"),
                        authorization_servers: args.mcp_authorization_server.clone(),
                        scopes: None,
                    });
                }
                let validator = validator.clone();
                // ACCESS-77: every call through `/mcp` on the record, as the socket's are.
                // DIST-26: without login, no Bearer is the local admin (`open`); one presented is checked.
                let upstream = menger::audit_calls::RecordedUpstream::new(service.clone(), validator, open.clone());
                use plexus_rpc::transport::plexus_transport_mcp::{router as mcp_router, McpBridge};
                // V2-64: how to find it from the domain alone — the AI
                // Catalog, the Server Card, llms.txt; public, like the
                // metadata, and only where /mcp is.
                match &open {
                    // DIST-26: without login, no Bearer is the local admin; one presented is checked as before.
                    Some(_) => {
                        tracing::info!("MCP:       {public}/mcp — no credential: the local admin");
                        menger::discovery::router_with(&public, menger::discovery::SignIn::None)
                            .merge(mcp_router(McpBridge::new(upstream, mcp)))
                    }
                    None => {
                        tracing::info!("MCP:       {public}/mcp — the login's callers: a session or a key proof as the Bearer");
                        menger::discovery::router(&public, !args.mcp_authorization_server.is_empty()).merge(mcp_router(McpBridge::new(upstream, mcp)))
                    }
                }
            }),
        };
        // DIST-14: bound before the banner, so the link answers when printed.
        let at = std::net::SocketAddr::new(args.bind, shell_port);
        let listener = tokio::net::TcpListener::bind(at).await.map_err(|e| anyhow::anyhow!("can't listen on {at} for the app: {e} — give another with --shell-port"))?;
        tokio::spawn(async move {
            if let Err(e) = shell::serve_on(listener, cfg, std::future::pending()).await {
                tracing::error!("shell server exited: {e}");
            }
        });
    }

    // DIST-29: SIGTERM and Ctrl-C end it cleanly — taken before anything
    // says where it runs.
    let mut endings = background::Endings::new()?;
    // DIST-14: serving, and the banner once the socket answers — the link
    // works the moment it is printed.
    ws_free(args.bind, ws_port)?;
    let serving = tokio::spawn(builder.build().await?.serve());
    let ws_at = std::net::SocketAddr::new(if args.bind.is_unspecified() { std::net::Ipv4Addr::LOCALHOST.into() } else { args.bind }, ws_port);
    for _ in 0..200 {
        if serving.is_finished() || tokio::net::TcpStream::connect(ws_at).await.is_ok() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    if serving.is_finished() {
        return serving.await?;
    }
    // DIST-14: where it runs, for `menger login` and `menger mcp` — a local
    // start's (DIST-26: with login or without). DIST-29: and every
    // background server's, which its command waits for, and `menger stop`
    // and `menger status` read: how it serves, and when its process started.
    let pid = std::process::id();
    let serving_as = first_run::Serving {
        version: env!("CARGO_PKG_VERSION").to_string(),
        mode: (&mode).into(),
        db: db_path.clone(),
        shell: !args.no_shell,
        mcp: !args.no_mcp,
        bind: args.bind,
        url: (mode == Mode::Providers).then(|| format!("{}/", wiring_public_url(&args.public_url, shell_port))),
    };
    if once.is_some() || open.is_some() || args.detached_child {
        first_run::Running { pid, ws_port, shell_port, started: background::process_start(pid), serving: Some(serving_as.clone()) }.write(&data_dir)?;
    }
    if args.detached_child {
        // DIST-29: in the background the banner is the command's, which
        // mints the link itself: the log gets where it runs, no token.
        println!("menger {} — listening (pid {pid}): the socket on {ws_port}, the app on {shell_port}, data {}", env!("CARGO_PKG_VERSION"), first_run::shown(&db_path));
        for m in &moved {
            println!("  note:  {m}");
        }
        background::keep_log_bounded(background::log_path(&data_dir));
    } else if !args.no_shell {
        // DIST-14: what a person reads — it runs, where to open it, the data,
        // how to stop it; with --open, the browser too.
        let url = match &once {
            Some(o) => first_run::link(shell_port, &o.mint()?),
            None => background::address(&serving_as, &data_dir, ws_port, shell_port)?,
        };
        let shown = background::show(&serving_as, &data_dir, ws_port, shell_port, &menger_name, url, &moved, false);
        let (url, local, bridged, add_argv) = (shown.url, shown.local, shown.bridged, shown.add_argv);
        print!("{}", shown.text);
        if args.open && !plexus_login::browser::open(&url) {
            println!("  (no browser to open here: open the link above yourself)");
        }
        // DIST-21: on a terminal, a small prompt — never read otherwise (a
        // unit's or a test's stdin is not ours to wait on).
        use std::io::IsTerminal as _;
        if local && std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
            println!("\n{}", if bridged { start::KEYS_LINE } else { start::KEYS_LINE_OPEN });
            let (once, url) = (once.clone(), url.clone());
            std::thread::spawn(move || {
                let open = || match &once {
                    Some(once) => match once.mint().map(|t| first_run::link(shell_port, &t)) {
                        Ok(link) if plexus_login::browser::open(&link) => "  opened in your browser".to_string(),
                        Ok(link) => format!("  no browser to open here: {link}"),
                        Err(e) => format!("  can't make a sign-in link: {e}"),
                    },
                    None if plexus_login::browser::open(&url) => "  opened in your browser".to_string(),
                    None => format!("  no browser to open here: {url}"),
                };
                let add = || if bridged { start::add(&add_argv, std::env::var_os("PATH").as_deref()) } else { "  this start serves no MCP".to_string() };
                start::prompt(std::io::stdin().lock(), std::io::stdout(), open, add);
            });
        }
    }
    // DIST-29: until the server ends, or SIGTERM or Ctrl-C ends it: then
    // `local.json` goes with it and the process exits 0 — its files are
    // SQLite's, whose every write is a transaction, and its locks the
    // process's, released as it exits.
    tokio::select! {
        joined = serving => joined?,
        how = endings.recv() => {
            first_run::Running::remove_if(&data_dir, pid);
            tracing::info!("stopped on {how}");
            if args.detached_child {
                println!("menger stopped on {how} (pid {pid})");
            }
            std::process::exit(0)
        }
    }
}

/// DIST-29: `menger` / `menger start` in the background — nothing started
/// when a server already runs on `data_dir` (its banner, exit 0); else the
/// server started again from this program with `argv` and `--foreground`
/// ([`background::spawn`]), waited for until it listens, and its banner
/// printed (`--open`: the browser opened from here). A server that ends
/// before it listens has its lines shown, and its exit code is this one's.
async fn start_in_background(args: &Args, data_dir: &std::path::Path, menger: &str, argv: Vec<std::ffi::OsString>) -> anyhow::Result<()> {
    use menger::background::{self as bg, Outcome};
    let open = |url: &str| {
        if args.open && !plexus_login::browser::open(url) {
            println!("  (no browser to open here: open the link above yourself)");
        }
    };
    if let Some(r) = bg::live(data_dir) {
        println!("menger is already running on {} (pid {}): nothing was started.", first_run::shown(data_dir), r.pid);
        let shown = bg::banner_of(&r, data_dir, menger, &[])?;
        print!("{}", shown.text);
        open(&shown.url);
        return Ok(());
    }
    let mut started = bg::spawn(&argv, data_dir)?;
    match bg::wait(&mut started, data_dir).await? {
        Outcome::Ready(r) => {
            // DIST-14: a port not given that was taken moved on, said.
            let moved: Vec<String> = [(args.port, "WebSocket", 4455, r.ws_port), (args.shell_port, "app", 4456, r.shell_port)]
                .into_iter()
                .filter(|(asked, _, from, to)| asked.is_none() && to != from)
                .map(|(_, what, from, to)| format!("port {from} was taken: the {what} is on {to}"))
                .collect();
            let shown = bg::banner_of(&r, data_dir, menger, &moved)?;
            print!("{}", shown.text);
            open(&shown.url);
            Ok(())
        }
        Outcome::Failed { code, said, earlier } => {
            for l in &said {
                eprintln!("{l}");
            }
            if said.is_empty() || earlier > 0 {
                eprintln!("menger: the server ended before it listened; its log: {}", first_run::shown(&started.log));
            }
            std::process::exit(if code == 0 { 1 } else { code })
        }
        Outcome::Interrupted => {
            eprintln!("menger: interrupted — the server it was starting was stopped.");
            std::process::exit(130)
        }
    }
}


/// SCALE-28: `--verify-derived` — the verdict on stdout, one difference a
/// line, and the exit code it means. Run off the async runtime: it reads
/// and scans the whole file.
async fn verify_derived(db_path: PathBuf) -> i32 {
    let path = db_path.clone();
    let verdict = tokio::task::spawn_blocking(move || Store::verify_derived(&path))
        .await
        .map_err(anyhow::Error::from)
        .and_then(|v| v);
    match verdict {
        Ok(Verdict::Consistent {
            tickets,
            runs,
            refs,
            groups,
            parents,
            blocked,
            ready,
            cells,
            bitmaps,
            tallies,
            holders,
            indexed,
            transitions,
            tombstones,
            shortcodes,
            revisions,
            uids,
        }) => {
            // SEARCH-2: and the search index, when the file has one.
            let search = match indexed {
                Some(n) => format!(", and the search index's {n} tickets' titles and text"),
                None => String::new(),
            };
            println!(
                "consistent: {} — {tickets} tickets; {runs} shortcode runs, {refs} dangling forward \
                 references, {groups} roll-up groups, the children and child_count of {parents} \
                 parents, the unsatisfied blockers of {blocked} tickets, a ready set of {ready}, \
                 every shortcode's status counts, {cells} cells' {bitmaps} bitmaps and counts, \
                 and the kept tree's {tallies} tally entries and {holders} holder containers{search} \
                 are what a scan of the tickets gives",
                db_path.display()
            );
            if indexed.is_none() {
                println!("{}: no search index yet (SEARCH-2) — the next open builds it", db_path.display());
            }
            // MENGER-13: the transition log, when the file has one.
            match transitions {
                Some(n) => println!(
                    "{}: the transition log's {n} transitions agree with the tickets and with each other (MENGER-13), and so do the births and status-since kept from them (FILTER-27) and the last touches (FILTER-30)",
                    db_path.display()
                ),
                None => println!("{}: no transition log yet (MENGER-13) — the next open begins it", db_path.display()),
            }
            // ACT-5: the tombstones, none of them a ticket.
            if let Some(n) = tombstones {
                println!("{}: {n} tombstone(s) of deleted tickets, none of them a ticket still (ACT-5)", db_path.display());
            }
            // ORG-3: the shortcodes and their namespaces.
            match shortcodes {
                Some(n) => println!(
                    "{}: {n} shortcode(s), each in the namespace where its root hangs gives it, no two of one code in one namespace, every full address distinct, every ticket's shortcode one of them and every pin a ticket or a tombstone (ORG-3)",
                    db_path.display()
                ),
                None => println!("{}: no shortcodes table yet (ORG-3) — the next open makes it", db_path.display()),
            }
            // TICKETS-7: the revisions, each ticket's latest the ticket as it is.
            match revisions {
                Some(n) => println!(
                    "{}: {n} revision(s), each ticket's numbered from 1 with none missing, its latest the ticket as it is, and every body they name kept under its hash (TICKETS-7)",
                    db_path.display()
                ),
                None => println!("{}: no revisions tables yet (TICKETS-7) — the next open makes them", db_path.display()),
            }
            // TICKETS-35: the uids, one each, none shared.
            match uids {
                Some(n) => println!(
                    "{}: {n} uid(s), one for every ticket and every tombstone, no two alike (TICKETS-35)",
                    db_path.display()
                ),
                None => println!("{}: no uids yet (TICKETS-35) — the next open mints one for every ticket and tombstone", db_path.display()),
            }
            0
        }
        Ok(Verdict::Differs(differences)) => {
            for d in &differences {
                println!("{d}");
            }
            println!("{}: {} difference(s) between the stored derived state and a scan", db_path.display(), differences.len());
            1
        }
        Ok(Verdict::NotStored(why)) => {
            println!("{}: {why}", db_path.display());
            1
        }
        Err(e) => {
            eprintln!("cannot verify {}: {e:#}", db_path.display());
            2
        }
    }
}

/// DIST-29: `port` at `bind` is free for the WebSocket, or the refusal that
/// says so (as the app's port's does).
fn ws_free(bind: std::net::IpAddr, port: u16) -> anyhow::Result<()> {
    let at = std::net::SocketAddr::new(bind, port);
    std::net::TcpListener::bind(at).map(drop).map_err(|e| anyhow::anyhow!("can't listen on {at} for the WebSocket: {e} — give another with --port"))
}

/// ACCESS-30: the public URL as the login reads it (plexus-login's default
/// when none is given), without a trailing `/`.
fn wiring_public_url(public_url: &Option<String>, shell_port: u16) -> String {
    public_url.clone().unwrap_or_else(|| format!("http://127.0.0.1:{shell_port}")).trim_end_matches('/').to_string()
}

/// IDENTITY-30: `--login-email <provider>[:<connection>]`, a button with no
/// label of its own.
fn parse_email(spec: &str) -> Result<LoginButton, String> {
    format!("email={spec}").parse()
}

/// IDENTITY-38: the dev sign-in runs only on the environment named test.
fn dev_login_allowed(env: Option<&str>) -> bool {
    env == Some("test")
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_dev_sign_in_is_test_s_alone() {
        assert!(super::dev_login_allowed(Some("test")));
        for env in [None, Some("prod"), Some("Test"), Some("dev"), Some("")] {
            assert!(!super::dev_login_allowed(env), "{env:?}");
        }
    }
}

