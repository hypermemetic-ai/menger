use menger_tickets_api::access::Access;
// V2-4: `tickets`, and the addresses, the grants its reach reads and the
// browser's sign-in — `members`, `orgs`, `session` (V2-25: `epics` went; the
// board is the organization's whole set).
use menger_tickets_api::{MembersActivation, OrgsActivation, ProviderOffer, SessionActivation, TicketsActivation};
// ACCESS-77: the record of every call, and the views as a member read from it.
use menger_tickets_api::{audit::{Audit, AuditStream}, AuditActivation, ViewsActivation};
use plexus_ui_service::{Compiler, Signers, UiActivation, UiStore, DEFAULT_CHANNEL, UI_DB_FILE};
// V2-24: the media service — a service of v2's own, its file its own, the
// ticket's permit asked of `tickets` through the seam.
use menger_media::{MediaActivation, MediaStore, MEDIA_DB_FILE};
// V2-29, NOTES-3: the notes service — notes on their own API and file.
use menger_notes::{NotesActivation, NotesStore, NOTES_DB_FILE};
// V2-31: the quota service — allowances per principal and source, its
// ledger its own file; every write reserved against the cap through the seam.
use menger_quota::{DiskUsage, Ledger, Plan, QuotaActivation, QuotaSeam, Statvfs, QUOTA_DB_FILE};
// CODE-2: the code service — a GitHub repository's commits fetched once and
// kept, its file and its blobs its own.
use menger_code::{CodeActivation, CodeService, CodeStore, CODE_DB_FILE};
// LOGS-2: the logs service — a typed table per log made from a JSON Schema,
// its file its own; a log's reach its ticket's, asked of `tickets` through the seam.
use menger_logs::{LogsActivation, LogsService, LogsStore, LOGS_DB_FILE};
// NOTES-22: the shares service — what one note or ticket anyone may read.
use menger_shares::{SharesActivation, SharesStore, SHARES_DB_FILE};
use menger_study::{StudyActivation, StudyStore, STUDY_DB_FILE};
use menger_tickets_api::store::{OpenPurge, SeedShape, SeedSpec, Store, StoreError, System, PURGE_EVERY};
use plexus_rpc::auth_core::grants::GrantsGeneration;
use plexus_rpc::core::plexus::{Activation, AuthBackend, AuthSetup, ChildRouter, DynamicHub, Provider as AuthProvider, ProviderKind as AuthKind};

use crate::auth_backend::MengerAuth;

/// AUTH-7: the methods any signed-in caller reaches under login, whatever
/// it holds or its ceiling — beside the protocol's own (`auth.whoami`,
/// `auth.logout`, `auth.requires`): who it is, its own grants (the app asks
/// before anything, and shows "no access yet" from it), and IDENTITY-42's
/// sessions (an agent's key holds nothing until an admin grants it).
/// V2-31: and their own usage (`quota.usage`) — a person with no grant yet
/// still sees what they store; V2-70: and its history (`quota.history`).
/// ACCESS-66: and its requests for a role — made, read and taken back.
/// ACCESS-73: and the note someone who holds nothing leaves for the admins.
/// V2-77: anyone signed in can list their uploads. Cancel checks the writer
/// or admin grant inside the method so a refusal discloses no upload.
pub const SIGNED_IN_GRANTS: [&str; 19] = [
    "session.whoami",
    "session.login",
    "session.logout",
    "session.providers",
    "members.mine",
    "members.access.request",
    "members.access.mine",
    "members.access.withdraw",
    "members.note",
    // ACCESS-80: a key asks to be connected, and reads its pairing code.
    "members.pair",
    "media.open_uploads",
    "media.cancel",
    "quota.usage",
    "quota.history",
    // ACCESS-77: your own calls, and the views of you, read and acknowledged.
    "audit.mine",
    "views.mine",
    "views.get",
    "views.acknowledge",
    "views.watch",
];

/// ACCESS-77: the record of every call's file when none is named — beside
/// the tickets file, never it ([`sibling_db_path`]: `audit.db`, or
/// `<stem>.audit.db`).
pub fn default_audit_db_path(db_path: &Path) -> PathBuf {
    sibling_db_path(db_path, "audit.db")
}

/// ACCESS-77: how many days a read's record is kept (`--audit-retention-days`;
/// set before the service is built). A write's, and a view's, are kept.
pub static AUDIT_RETENTION_DAYS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(menger_tickets_api::audit::RETENTION_DAYS_DEFAULT);
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

/// The default database location when no override is given: a per-user
/// data directory's `local.db` (`~/.local/share/menger/local.db` on Linux).
/// DIST-14: never `tickets.db`, prod's file on a machine that runs it
/// (prod, test and the image name theirs).
pub fn default_db_path() -> PathBuf {
    crate::first_run::default_data_dir().join(crate::first_run::DB_FILE)
}

/// SCRATCH-NAMES: the names menger gives a tickets file itself — `tickets.db`
/// (prod's, test's and the image's) and `local.db` (the data directory's,
/// DIST-14). Beside a tickets file of one of these names the other services'
/// files keep their plain names (`ui.db`, `media.db`, `notes.db`, `quota.db`,
/// `code.db`, `logs.db`, `shares.db`, `study.db`).
pub const DATA_DIR_DB_FILES: [&str; 2] = ["tickets.db", crate::first_run::DB_FILE];

/// SCRATCH-NAMES: where a service's file `plain` (`media.db`) goes when its
/// flag names none. The rule: beside the tickets file `db_path`; under the
/// plain name when the tickets file's name is a data directory's
/// ([`DATA_DIR_DB_FILES`]: `tickets.db`, `local.db`), else under the tickets
/// file's stem — `/tmp/menger-X.db` → `/tmp/menger-X.media.db`. So servers
/// whose databases share a directory share no other file, and every file of
/// a dev server carries its name (`scripts/cleanup-gate.sh X` takes them
/// all), as its sessions do ([`sessions_file`]). Never the tickets file: a
/// plain name sits beside `tickets.db` or `local.db`, a stemmed one is the
/// tickets file's stem and more. A flag that names a file always wins.
pub fn sibling_db_path(db_path: &Path, plain: &str) -> PathBuf {
    let data_dirs = db_path.file_name().and_then(|n| n.to_str()).is_some_and(|n| DATA_DIR_DB_FILES.contains(&n));
    let name = if data_dirs {
        plain.to_string()
    } else {
        let stem = db_path.file_stem().map_or_else(|| "menger".into(), |s| s.to_string_lossy().into_owned());
        format!("{stem}.{plain}")
    };
    db_path.parent().map_or_else(|| PathBuf::from(&name), |d| d.join(&name))
}

/// UI-3: the ui service's file when `--ui-db-path` names none — beside the
/// tickets file, never it ([`sibling_db_path`]: `ui.db`, or `<stem>.ui.db`).
pub fn default_ui_db_path(db_path: &Path) -> PathBuf {
    sibling_db_path(db_path, UI_DB_FILE)
}

/// UI-15: the ui service's channel when `--ui-channel` names none — the
/// environment's own name for `test` and `prod` (`--env`), else the default
/// channel (the plain `live` row), so a dev server and every test from
/// before serve the pointer they always did.
pub fn default_ui_channel(env: Option<&str>) -> &'static str {
    match env {
        Some("test") => "test",
        Some("prod") => "prod",
        _ => DEFAULT_CHANNEL,
    }
}

/// V2-24: the media service's file when `--media-db-path` names none —
/// beside the tickets file, never it nor the ui file ([`sibling_db_path`]:
/// `media.db`, or `<stem>.media.db`).
pub fn default_media_db_path(db_path: &Path) -> PathBuf {
    sibling_db_path(db_path, MEDIA_DB_FILE)
}

/// V2-29, NOTES-3: the notes service's file when `--notes-db-path` names none — beside
/// the tickets file, never it nor the ui or media file ([`sibling_db_path`]:
/// `notes.db`, or `<stem>.notes.db`).
pub fn default_notes_db_path(db_path: &Path) -> PathBuf {
    sibling_db_path(db_path, NOTES_DB_FILE)
}

/// V2-31: the quota service's file when `--quota-db-path` names none —
/// beside the tickets file, never it ([`sibling_db_path`]: `quota.db`, or
/// `<stem>.quota.db`).
pub fn default_quota_db_path(db_path: &Path) -> PathBuf {
    sibling_db_path(db_path, QUOTA_DB_FILE)
}

/// CODE-2: the code service's file when `--code-db-path` names none — beside
/// the tickets file, never it ([`sibling_db_path`]: `code.db`, or
/// `<stem>.code.db`).
pub fn default_code_db_path(db_path: &Path) -> PathBuf {
    sibling_db_path(db_path, CODE_DB_FILE)
}

/// LOGS-2: the logs service's file when `--logs-db-path` names none — beside
/// the tickets file, never it ([`sibling_db_path`]: `logs.db`, or
/// `<stem>.logs.db`).
pub fn default_logs_db_path(db_path: &Path) -> PathBuf {
    sibling_db_path(db_path, LOGS_DB_FILE)
}

/// NOTES-22: the shares service's file when `--shares-db-path` names none.
pub fn default_shares_db_path(db_path: &Path) -> PathBuf {
    sibling_db_path(db_path, SHARES_DB_FILE)
}

/// The study service's file beside the tickets database.
pub fn default_study_db_path(db_path: &Path) -> PathBuf {
    sibling_db_path(db_path, STUDY_DB_FILE)
}

/// CODE-2: where the code service keeps its files' bytes when
/// `--code-blob-dir` names none — `<stem>.code.blobs/` beside a code file
/// named after its tickets file (`/tmp/menger-X.code.db` →
/// `/tmp/menger-X.code.blobs`), as media's are; beside any other code file,
/// `code/blobs` (`menger_code::default_blob_dir`).
pub fn default_code_blob_dir(code_db: &Path) -> PathBuf {
    let suffix = format!(".{CODE_DB_FILE}");
    match code_db.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(&suffix)) {
        Some(stem) if !stem.is_empty() => {
            let name = format!("{stem}.code.blobs");
            code_db.parent().map_or_else(|| PathBuf::from(&name), |d| d.join(&name))
        }
        _ => menger_code::default_blob_dir(code_db),
    }
}

/// FRAME-21: the login's session journal's suffix — `<stem>.sessions.jsonl`
/// beside the tickets file (`tickets.db` → `tickets.sessions.jsonl`), so a
/// restart (a deploy) signs no one out.
pub const SESSIONS_FILE: &str = "sessions.jsonl";

/// FRAME-21: where the sessions of the service on `db_path` are kept: beside
/// it, named for it — two servers whose databases share a directory
/// (`/tmp/menger-<gate>.db`) never share, or lock each other out of, one
/// table.
pub fn sessions_file(db_path: &Path) -> PathBuf {
    let stem = db_path.file_stem().map_or_else(|| "menger".into(), |s| s.to_string_lossy().into_owned());
    let name = format!("{stem}.{SESSIONS_FILE}");
    db_path.parent().map_or_else(|| PathBuf::from(&name), |d| d.join(&name))
}

/// UI-3: what the `ui` activation and the shell's `/app/*` are built over —
/// the store on its own file and the signers a push may be signed by.
#[derive(Clone)]
pub struct UiSetup {
    pub store: Arc<UiStore>,
    pub signers: Signers,
    /// UI-7: the compiler module (`--ui-compiler`) every push compiles its
    /// sources in; none: the trees are stored as given (`compiled: false`).
    pub compiler: Option<Compiler>,
    /// NOTES-2: the Svelte compiler module (`--ui-svelte-compiler`) the
    /// service compiles `svelte/1` in — what `ui.author` takes, and each
    /// source of a push; none: an authored `svelte/1` source is refused
    /// `no_compiler`, a pushed module taken as given.
    pub svelte: Option<plexus_ui_service::SvelteCompiler>,
    /// STUDIO-3: the key `ui.author` signs an editor's version with
    /// (`--ui-author-key`); none: every author refused `no_signer`.
    pub author: Option<plexus_ui_service::AuthorKey>,
    /// SV-6: rhx taken (`--ui-allow-rhx`); false, the default: every push
    /// and `ui.author` carrying an `rhx/1` component refused `rhx_disabled`.
    pub allow_rhx: bool,
    /// The most a pushed or authored manifest may be (`--ui-manifest-max`); none: no cap.
    pub manifest_max: Option<usize>,
    /// PKG-7: the npm registry the service takes packages from
    /// (`--ui-registry`); none: every `ui packages add` refused
    /// `no_registry`.
    pub registry: Option<String>,
}

impl UiSetup {
    /// The store at `path` (`--ui-db-path`), pushes signed by `signers`
    /// (`--ui-signer`) — on the default channel.
    pub fn open(path: &Path, signers: Signers) -> anyhow::Result<Self> {
        Self::open_on(path, signers, DEFAULT_CHANNEL)
    }

    /// UI-15: [`Self::open`] on `channel` (`--ui-channel`): the live pointer
    /// this environment serves and moves in a file another environment may
    /// share.
    pub fn open_on(path: &Path, signers: Signers, channel: &str) -> anyhow::Result<Self> {
        // The data directory may not exist yet on a first start (the
        // tickets store makes it only when it opens, after this): make it.
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|e| anyhow::anyhow!("{}: {e}", dir.display()))?;
        }
        let store = UiStore::open_channel(path, channel).map_err(|e| anyhow::anyhow!("{} (--ui-channel {channel}): {e}", path.display()))?;
        tracing::info!("ui:        {} (channel {channel})", path.display());
        Ok(Self { store: Arc::new(store), signers, compiler: None, svelte: None, author: None, allow_rhx: false, manifest_max: None, registry: None })
    }

    /// UI-15: the channel the store is on.
    pub fn channel(&self) -> &str {
        self.store.channel()
    }

    /// UI-7: pushes compile in `compiler` (`--ui-compiler`).
    pub fn compiling(mut self, compiler: Option<Compiler>) -> Self {
        self.compiler = compiler;
        self
    }

    /// NOTES-2: `svelte/1` compiled in `svelte` (`--ui-svelte-compiler`).
    pub fn svelte_compiling(mut self, svelte: Option<plexus_ui_service::SvelteCompiler>) -> Self {
        self.svelte = svelte;
        self
    }

    /// SV-6: rhx switched back on (`--ui-allow-rhx`).
    pub fn allowing_rhx(mut self, allow: bool) -> Self {
        self.allow_rhx = allow;
        self
    }

    /// Manifests capped at `max` bytes (`--ui-manifest-max`); none, the default: no cap.
    pub fn manifest_max(mut self, max: Option<usize>) -> Self {
        self.manifest_max = max;
        self
    }

    /// STUDIO-3: `ui.author` signs with `key` (`--ui-author-key`).
    pub fn authoring(mut self, key: Option<plexus_ui_service::AuthorKey>) -> Self {
        self.author = key;
        self
    }

    /// PKG-7: packages are fetched from `registry` (`--ui-registry`), an
    /// https origin; they are made in the Svelte compiler module.
    pub fn registry(mut self, registry: Option<String>) -> Self {
        self.registry = registry;
        self
    }

    /// The store beside the tickets file ([`default_ui_db_path`]), with no
    /// signer — every push refused `no_signer`.
    pub fn beside(db_path: &Path) -> anyhow::Result<Self> {
        Self::open(&default_ui_db_path(db_path), Signers::none())
    }
}

/// V2-24: what the `media` activation and the shell's `/media/<hash>` are
/// built over — the store on its own file, and (EDITOR-10) where its bytes
/// live, the cap on one upload if the server names one, the links a test
/// lets through, and the allowance every byte is asked of.
#[derive(Clone)]
pub struct MediaSetup {
    pub store: Arc<MediaStore>,
    pub max_upload: Option<u64>,
    pub remote: menger_media::Remote,
    /// The allowance every byte is asked of — V2-31: the quota service's
    /// meter ([`MediaSetup::metered`]; the builder meters it always).
    pub allowance: Arc<dyn menger_media::Allowance>,
}

/// SCRATCH-NAMES: where the disk store keeps the bytes when
/// `--media-blob-dir` names none — `<stem>.media.blobs/` beside a media file
/// named after its tickets file (`/tmp/menger-X.media.db` →
/// `/tmp/menger-X.media.blobs`, [`sibling_db_path`]), so it is that
/// server's too; beside any other media file, `media/blobs` as before
/// (`menger_media::default_blob_dir`).
pub fn default_media_blob_dir(media_db: &Path) -> PathBuf {
    let suffix = format!(".{MEDIA_DB_FILE}");
    match media_db.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(&suffix)) {
        Some(stem) if !stem.is_empty() => {
            let name = format!("{stem}.media.blobs");
            media_db.parent().map_or_else(|| PathBuf::from(&name), |d| d.join(&name))
        }
        _ => menger_media::default_blob_dir(media_db),
    }
}

/// EDITOR-10: the blob store `--media-store` names — `disk` (at
/// `--media-blob-dir`, or [`default_media_blob_dir`]); `s3` is refused
/// until it is built.
pub fn media_blobs(kind: &str, dir: Option<&Path>, media_db: &Path) -> anyhow::Result<Arc<dyn menger_media::BlobStore>> {
    match kind.trim().to_ascii_lowercase().as_str() {
        "disk" => {
            let root = dir.map(Path::to_path_buf).unwrap_or_else(|| default_media_blob_dir(media_db));
            let disk = menger_media::DiskStore::open(&root).map_err(|e| anyhow::anyhow!("--media-blob-dir {}: {e}", root.display()))?;
            Ok(Arc::new(disk))
        }
        "s3" => anyhow::bail!("--media-store s3: not built yet (V2-32); use --media-store disk"),
        other => anyhow::bail!("--media-store {other}: disk or s3"),
    }
}

impl MediaSetup {
    /// The store at `path` (`--media-db-path`), its bytes on the disk beside
    /// it; the directory made if missing.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        Self::open_with(path, media_blobs("disk", None, path)?)
    }

    /// The store at `path`, its bytes in `blobs`.
    pub fn open_with(path: &Path, blobs: Arc<dyn menger_media::BlobStore>) -> anyhow::Result<Self> {
        let described = blobs.describe();
        let store = MediaStore::open_with(path, blobs).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        tracing::info!("media:     {} ({} files; bytes on {described})", path.display(), store.count());
        Ok(Self { store: Arc::new(store), max_upload: None, remote: menger_media::Remote::new(), allowance: Arc::new(menger_media::Unlimited) })
    }

    /// The store beside the tickets file ([`default_media_db_path`]).
    pub fn beside(db_path: &Path) -> anyhow::Result<Self> {
        Self::open(&default_media_db_path(db_path))
    }

    /// The cap on one upload (`--media-max-bytes`); none: the allowance alone.
    pub fn max_upload(mut self, max: Option<u64>) -> Self {
        self.max_upload = max;
        self
    }

    /// V2-31: every byte asked of the quota service, through `meter` (the
    /// slot the builder attaches the seam to).
    pub fn metered(mut self, meter: &menger_quota::MeterSlot) -> Self {
        self.allowance = Arc::new(crate::quota_allowance::Metered(meter.clone()));
        self
    }

    /// For tests alone: `ip:port` pairs links may be read from although not public.
    pub fn fetch_allow(mut self, allow: Vec<std::net::SocketAddr>) -> Self {
        if !allow.is_empty() {
            tracing::warn!("media:     reading links from {allow:?} although not public (--media-fetch-allow: a test's)");
            self.remote = menger_media::Remote::allowing(allow);
        }
        self
    }
}

/// V2-29: what the `notes` activation is built over — the store on its own
/// file.
#[derive(Clone)]
pub struct NotesSetup {
    pub store: Arc<NotesStore>,
}

impl NotesSetup {
    /// The store at `path` (`--notes-db-path`); the directory made if missing.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let store = NotesStore::open(path).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        tracing::info!("notes:     {} ({} notes)", path.display(), store.count());
        Ok(Self { store: Arc::new(store) })
    }

    /// The store beside the tickets file ([`default_notes_db_path`]) — NOTES-3:
    /// its `docs` twin moved to it first ([`crate::notes_move::beside`]).
    pub fn beside(db_path: &Path) -> anyhow::Result<Self> {
        Self::open(&crate::notes_move::beside(db_path)?)
    }
}

/// V2-31: what the `quota` activation is built over — the ledger on its own
/// file, from a plan when the file is new, and the disk the box guard reads.
#[derive(Clone)]
pub struct QuotaSetup {
    pub ledger: Arc<Ledger>,
    pub disk: Arc<dyn DiskUsage>,
}

impl QuotaSetup {
    /// The ledger at `path` (`--quota-db-path`), a fresh file taking `plan`
    /// (`--quota-plan`; the built-in free tier); the box guard reads the disk
    /// that holds it.
    pub fn open(path: &Path, plan: &Plan) -> anyhow::Result<Self> {
        let ledger = Ledger::open(path, plan).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        tracing::info!("quota:     {} (plan {}; {} reservation(s) open)", path.display(), ledger.settings().plan, ledger.open_holds());
        let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        Ok(Self { ledger: Arc::new(ledger), disk: Arc::new(Statvfs::new(dir)) })
    }

    /// The ledger beside the tickets file ([`default_quota_db_path`]), the built-in plan.
    pub fn beside(db_path: &Path) -> anyhow::Result<Self> {
        Self::open(&default_quota_db_path(db_path), &Plan::built_in())
    }

    /// The box guard reads `disk` instead (a test's fake).
    pub fn guarding(mut self, disk: Arc<dyn DiskUsage>) -> Self {
        self.disk = disk;
        self
    }
}

/// CODE-2: what the `code` activation is built over — the store on its own
/// file and blob directory, the kept bytes' cap, where GitHub is read (a
/// test's stand-in through `--code-github-at`), and the allowance every new
/// byte is asked of.
#[derive(Clone)]
pub struct CodeSetup {
    pub store: Arc<CodeStore>,
    pub max_bytes: u64,
    pub github: menger_code::GitHub,
    /// The allowance every new byte is asked of — the quota service's
    /// meter ([`CodeSetup::metered`]; the builder meters it always).
    pub allowance: Arc<dyn menger_code::Allowance>,
}

impl CodeSetup {
    /// The store at `path` (`--code-db-path`), its blobs under `blobs`
    /// (`--code-blob-dir`, else [`default_code_blob_dir`]); each made if missing.
    pub fn open(path: &Path, blobs: Option<&Path>) -> anyhow::Result<Self> {
        let root = blobs.map(Path::to_path_buf).unwrap_or_else(|| default_code_blob_dir(path));
        let store = CodeStore::open(path, &root).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        let commits = store.kept().map(|k| k.len()).unwrap_or(0);
        tracing::info!("code:      {} ({commits} commits kept; bytes in {})", path.display(), root.display());
        Ok(Self { store: Arc::new(store), max_bytes: menger_code::DEFAULT_MAX_BYTES, github: menger_code::GitHub::new(), allowance: Arc::new(menger_code::Unlimited) })
    }

    /// The store beside the tickets file ([`default_code_db_path`]).
    pub fn beside(db_path: &Path) -> anyhow::Result<Self> {
        Self::open(&default_code_db_path(db_path), None)
    }

    /// The kept bytes held under `max` (`--code-max-bytes`); none: 5 GiB.
    pub fn max_bytes(mut self, max: Option<u64>) -> Self {
        self.max_bytes = max.unwrap_or(menger_code::DEFAULT_MAX_BYTES);
        self
    }

    /// Every new byte asked of the quota service, through `meter`.
    pub fn metered(mut self, meter: &menger_quota::MeterSlot) -> Self {
        self.allowance = Arc::new(crate::quota_allowance::CodeMetered(meter.clone()));
        self
    }

    /// For tests alone: GitHub's two addresses read from a local server at
    /// `at`, let through although it is not public.
    pub fn github_at(mut self, at: Option<std::net::SocketAddr>) -> Self {
        if let Some(at) = at {
            tracing::warn!("code:      reading GitHub from http://{at} — a stand-in (--code-github-at: a test's)");
            self.github = menger_code::GitHub::at(at);
        }
        self
    }
}

/// LOGS-2: what the `logs` activation is built over — the store on its own
/// file, and the allowance every kept entry is asked of.
#[derive(Clone)]
pub struct LogsSetup {
    pub store: Arc<LogsStore>,
    /// The allowance every kept byte is asked of — the quota service's
    /// meter ([`LogsSetup::metered`]; the builder meters it always).
    pub allowance: Arc<dyn menger_logs::Allowance>,
}

impl LogsSetup {
    /// The store at `path` (`--logs-db-path`), made if missing.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let store = LogsStore::open(path).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        tracing::info!("logs:      {} ({} logs)", path.display(), store.count());
        Ok(Self { store: Arc::new(store), allowance: Arc::new(menger_logs::Unlimited) })
    }

    /// The store beside the tickets file ([`default_logs_db_path`]).
    pub fn beside(db_path: &Path) -> anyhow::Result<Self> {
        Self::open(&default_logs_db_path(db_path))
    }

    /// Every kept byte asked of the quota service, through `meter`.
    pub fn metered(mut self, meter: &menger_quota::MeterSlot) -> Self {
        self.allowance = Arc::new(crate::quota_allowance::LogsMetered(meter.clone()));
        self
    }
}

/// NOTES-22: what the `shares` activation and the public pages are over.
#[derive(Clone)]
pub struct SharesSetup {
    pub store: Arc<SharesStore>,
    /// Attached to the running service by the builder.
    pub seam: menger_shares::Seam,
}

impl SharesSetup {
    /// The store at `path` (`--shares-db-path`), made if missing.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let store = SharesStore::open(path).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        tracing::info!("shares:    {} ({} public)", path.display(), store.count());
        Ok(Self { store: Arc::new(store), seam: menger_shares::Seam::default() })
    }

    /// The store beside the tickets file ([`default_shares_db_path`]).
    pub fn beside(db_path: &Path) -> anyhow::Result<Self> {
        Self::open(&default_shares_db_path(db_path))
    }
}

/// ACT-5: the purge of deleted tickets' bodies past their 30 days — at start,
/// then every [`PURGE_EVERY`], for the life of the process. A failure is
/// logged and tried again at the next turn: a body kept a day longer harms
/// nothing.
/// ACCESS-11: as the store's [`System`] — the server's own upkeep.
fn purge_daily(store: Arc<Store>, system: Arc<System>) {
    tokio::spawn(async move {
        loop {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
            match store.purge(&system, now).await {
                Ok(ids) if !ids.is_empty() => tracing::info!("ACT-5: purged the bodies of {} deleted ticket(s): {}", ids.len(), ids.join(", ")),
                Ok(_) => {}
                Err(e) => tracing::warn!("ACT-5: the purge of deleted tickets' bodies failed ({e}) — tried again in a day"),
            }
            tokio::time::sleep(PURGE_EVERY).await;
        }
    });
}

/// Builds the `menger` service with every activation registered — `tickets` and
/// (COMMENT-2) `comments`, over one store, and (IDENTITY-14) `session` —
/// behind `access` (ACCESS-24: always the gate; there is no open mode).
///
/// Opens the database at `db_path` (the system of record — a fresh
/// location is an empty store), loads every ticket into the service-wide
/// cache, and reports the effective location, how many tickets loaded,
/// and how long the load took. The cache keeps the only database handle
/// in the process. SCALE-14: the store does — the writer and its read-only
/// connections — and the cache holds each ticket's row, not its body.
pub async fn build_rpc(db_path: &Path, access: Access) -> anyhow::Result<Arc<DynamicHub>> {
    build_rpc_with(db_path, None, access).await
}

/// [`build_rpc`], optionally seeding synthetic tickets first (PERF-2).
/// Seeding happens after the load and before anything serves: the
/// store's bulk path writes through to the database in a few
/// transactions, then the cache holds them like any other ticket. A
/// database that already holds tickets refuses the seed — with the
/// count, the path, and the flag that overrides — unless
/// `SeedSpec::into_existing` is set.
pub async fn build_rpc_with(
    db_path: &Path,
    seed: Option<SeedSpec>,
    access: Access,
) -> anyhow::Result<Arc<DynamicHub>> {
    build_rpc_seeded(db_path, seed, SeedShape::Flat, access).await
}

/// FILTER-13: [`build_rpc_with`], the seed in a given shape ([`SeedShape`]).
pub async fn build_rpc_seeded(
    db_path: &Path,
    seed: Option<SeedSpec>,
    shape: SeedShape,
    access: Access,
) -> anyhow::Result<Arc<DynamicHub>> {
    build_rpc_offering(db_path, seed, shape, Vec::new(), access).await
}

/// IDENTITY-15: [`build_rpc_seeded`], with `session.providers` offering
/// these providers (main's `--auth-provider`s). IDENTITY-19: and every
/// `tickets` and `comments` method behind `access`.
///
/// AUTH-7: the service carries the protocol's gate and `auth` activation
/// ([`build_rpc_login`]) over a backend that mints sessions on a signed-in
/// connection but has no login page to send a person to (`auth.login
/// {browser}` is refused) — what the tests that wire their own transport
/// need.
pub async fn build_rpc_offering(
    db_path: &Path,
    seed: Option<SeedSpec>,
    shape: SeedShape,
    offers: Vec<ProviderOffer>,
    access: Access,
) -> anyhow::Result<Arc<DynamicHub>> {
    let providers: Vec<AuthProvider> =
        offers.iter().map(|o| AuthProvider { name: o.name.clone(), kind: AuthKind::Browser, label: None }).collect();
    let backend = Arc::new(MengerAuth::new(access.clone(), providers, None, crate::login_access::BRANDING.app));
    build_rpc_login(db_path, seed, shape, offers, access, backend, None, menger_tickets_api::store::BODY_MAX_DEFAULT).await
}

/// AUTH-7: the service, the protocol's gate in front of every call and its
/// `auth` activation, over `backend` and the store's roles, members and
/// scopes ([`Access::book`]): `with_auth`, the declared roles seeded,
/// menger's own signed-in methods ([`SIGNED_IN_GRANTS`]), and
/// `resource_metadata` (RFC 9728's URL) named to an anonymous `_info`.
/// ACCESS-24: always — there is no service without the gate — and before it is
/// built, what open mode planted is purged ([`purge_planted`]).
#[allow(clippy::too_many_arguments)]
pub async fn build_rpc_login(
    db_path: &Path,
    seed: Option<SeedSpec>,
    shape: SeedShape,
    offers: Vec<ProviderOffer>,
    access: Access,
    backend: Arc<dyn AuthBackend>,
    resource_metadata: Option<String>,
    body_max: usize,
) -> anyhow::Result<Arc<DynamicHub>> {
    let ui = UiSetup::beside(db_path)?;
    build_rpc_ui(db_path, seed, shape, offers, access, backend, resource_metadata, body_max, ui).await
}

/// UI-3: [`build_rpc_login`], the `ui` activation over `ui` (main's
/// `--ui-db-path` and `--ui-signer`) registered beside `tickets`.
#[allow(clippy::too_many_arguments)]
pub async fn build_rpc_ui(
    db_path: &Path,
    seed: Option<SeedSpec>,
    shape: SeedShape,
    offers: Vec<ProviderOffer>,
    access: Access,
    backend: Arc<dyn AuthBackend>,
    resource_metadata: Option<String>,
    body_max: usize,
    ui: UiSetup,
) -> anyhow::Result<Arc<DynamicHub>> {
    build_rpc_ui_over(db_path, seed, shape, offers, access, backend, resource_metadata, body_max, ui, |store, access| {
        TicketsActivation::with_access(store, access)
    })
    .await
}

/// UI-7: [`build_rpc_ui`] with the activation registered as `tickets` made
/// by `tickets` over the store and the rule — main's is
/// [`TicketsActivation`]; a test's may be a reduced service, to show the
/// ui service reads the running one through the seam, never a copy. The
/// ui activation's seam is attached to the service built here. V2-24: the
/// media service on its file beside the tickets file
/// ([`MediaSetup::beside`]); main names it ([`build_rpc_services`]).
#[allow(clippy::too_many_arguments)]
pub async fn build_rpc_ui_over<T, F>(
    db_path: &Path,
    seed: Option<SeedSpec>,
    shape: SeedShape,
    offers: Vec<ProviderOffer>,
    access: Access,
    backend: Arc<dyn AuthBackend>,
    resource_metadata: Option<String>,
    body_max: usize,
    ui: UiSetup,
    tickets: F,
) -> anyhow::Result<Arc<DynamicHub>>
where
    T: Activation + ChildRouter + Clone + 'static,
    F: FnOnce(Arc<Store>, Access) -> T,
{
    let media = MediaSetup::beside(db_path)?;
    let notes = NotesSetup::beside(db_path)?;
    let quota = QuotaSetup::beside(db_path)?;
    let code = CodeSetup::beside(db_path)?;
    let logs = LogsSetup::beside(db_path)?;
    let shares = SharesSetup::beside(db_path)?;
    build_rpc_services(db_path, seed, shape, offers, access, backend, resource_metadata, body_max, ui, media, notes, quota, code, logs, shares, Vec::new(), tickets).await
}

/// V2-24: [`build_rpc_ui_over`] with the media service over `media` (main's
/// `--media-db-path`) — V2-31: and the quota service over `quota` (main's
/// `--quota-db-path`, `--quota-plan`) — registered beside `tickets` and `ui` — every service
/// of v2's, in one process (V2-1): the media service's seam is attached to
/// the service built here, so a put asks `tickets.may` through it as the caller.
/// V2-29: and the notes service over `notes` (`--notes-db-path`), its seam
/// attached the same way (the gate on a note's organization,
/// `orgs.list` as the caller). POLYGLOT-5 (V2-44): each of `children` — a
/// `--child`, an activation in another process — mounted beside them, behind
/// the same gate; one named like a service of menger's own is refused.
/// CODE-2: and the code service over `code` (`--code-db-path`,
/// `--code-blob-dir`, `--code-max-bytes`), every new byte reserved through
/// the quota service's meter. LOGS-2: and the logs service over `logs`
/// (`--logs-db-path`), its seam attached as media's is (`tickets.get` and
/// `tickets.may` as the caller), every kept entry reserved through the meter.
#[allow(clippy::too_many_arguments)]
pub async fn build_rpc_services<T, F>(
    db_path: &Path,
    seed: Option<SeedSpec>,
    shape: SeedShape,
    offers: Vec<ProviderOffer>,
    access: Access,
    backend: Arc<dyn AuthBackend>,
    resource_metadata: Option<String>,
    body_max: usize,
    ui: UiSetup,
    media: MediaSetup,
    notes: NotesSetup,
    quota: QuotaSetup,
    code: CodeSetup,
    logs: LogsSetup,
    shares: SharesSetup,
    children: Vec<plexus_rpc::core::plexus::RemoteChild>,
    tickets: F,
) -> anyhow::Result<Arc<DynamicHub>>
where
    T: Activation + ChildRouter + Clone + 'static,
    F: FnOnce(Arc<Store>, Access) -> T,
{
    let study = open_study(&default_study_db_path(db_path))?;
    build_rpc_with_study(db_path, seed, shape, offers, access, backend, resource_metadata, body_max, ui, media, notes, quota, code, logs, shares, study, children, tickets).await
}

pub(crate) fn open_study(path: &Path) -> anyhow::Result<Arc<StudyStore>> {
    if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let store = StudyStore::open(path).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    tracing::info!("study:     {}", path.display());
    Ok(Arc::new(store))
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn build_rpc_with_study<T, F>(
    db_path: &Path,
    seed: Option<SeedSpec>,
    shape: SeedShape,
    offers: Vec<ProviderOffer>,
    access: Access,
    backend: Arc<dyn AuthBackend>,
    resource_metadata: Option<String>,
    body_max: usize,
    ui: UiSetup,
    media: MediaSetup,
    notes: NotesSetup,
    quota: QuotaSetup,
    code: CodeSetup,
    logs: LogsSetup,
    shares: SharesSetup,
    study: Arc<StudyStore>,
    children: Vec<plexus_rpc::core::plexus::RemoteChild>,
    tickets: F,
) -> anyhow::Result<Arc<DynamicHub>>
where
    T: Activation + ChildRouter + Clone + 'static,
    F: FnOnce(Arc<Store>, Access) -> T,
{
    let path = db_path.to_path_buf();
    let started = Instant::now();
    // MENGER-15: and its cap on a body (`--max-body-bytes`).
    let store = tokio::task::spawn_blocking(move || Store::open(&path)).await??.with_body_max(body_max);
    // ACCESS-10: the store's System — the builder reads as it, then hands
    // it to the access layer.
    let system = Arc::new(store.system().expect("a store just opened holds its System"));
    tracing::info!("database: {}", db_path.display());
    tracing::info!(
        "loaded {} tickets from the database in {:.1} ms",
        store.count(&*system),
        started.elapsed().as_secs_f64() * 1000.0
    );

    let store = match seed {
        None => store,
        Some(spec) => {
            let seeding = Arc::clone(&system);
            let (store, report) = tokio::task::spawn_blocking(move || {
                let outcome = store.seed_synthetic_shaped(&seeding, spec, shape);
                (store, outcome)
            })
            .await?;
            match report {
                Ok(r) => {
                    tracing::info!(
                        "seeded {} synthetic tickets in {:.1} ms (seed value {}, shape {:?}, {} epics, \
                         {} blocked_by edges; generate {:.1} ms, persist {:.1} ms); \
                         store now holds {} tickets",
                        r.count,
                        r.elapsed.as_secs_f64() * 1000.0,
                        spec.seed,
                        shape,
                        r.epics,
                        r.edges,
                        r.generate.as_secs_f64() * 1000.0,
                        r.persist.as_secs_f64() * 1000.0,
                        store.count(&*system)
                    );
                }
                Err(StoreError::SeedRefused { existing }) => anyhow::bail!(
                    "refusing to seed {} synthetic tickets: {} already holds {existing} ticket(s). \
                     Point --db-path at a fresh file, or pass --seed-into-existing \
                     (MENGER_SEED_INTO_EXISTING=1) to add them anyway. Nothing was changed.",
                    spec.count,
                    db_path.display()
                ),
                Err(e) => anyhow::bail!("seeding failed: {e}"),
            }
            store
        }
    };

    // COMMENT-2: `comments` beside `tickets`, over the same store — one
    // cache, one database handle. IDENTITY-14: `session`, holding nothing,
    // reports who each connection is.
    let store = Arc::new(store);
    // ACT-5: a deleted ticket's body is kept 30 days for its undo — purged
    // past that now, and every day after, inside the server.
    purge_daily(Arc::clone(&store), Arc::clone(&system));
    // ACCESS-24: grants planted while open, gone before anything is served.
    purge_planted(&store, &system, &access.admins()).await?;
    personal_orgs(&store, &system, &access.admins()).await?;
    // COMPS-5: every definition the bodies hold registered in plexus-ui before anything is served —
    // idempotent, so only the first start of a release that carries it writes.
    crate::backfill::backfill(&store, &system, &ui.store, ui.author.as_ref()).await?;
    // NOTES-3: a stored role that grants `docs.<method>` grants `notes.<method>` too — once.
    crate::notes_move::roles(&store, &system).await?;
    // IDENTITY-21: the members that decide, from the same store.
    access.attach_with(Arc::clone(&store), system);
    // UI-7: the activation registered as `tickets` is the caller's to make
    // (main's: TicketsActivation).
    let tickets = tickets(Arc::clone(&store), access.clone());
    // V2-4: `tickets` — its children with it — and the addresses, the
    // grants its reach reads and the browser's sign-in, until the identity
    // service takes them. UI-3: `ui` beside them — the UI's versions, over
    // its own file.
    // UI-7: and its pushes compiled in `--ui-compiler`'s module.
    // FRAME-5: the framework's, its caller the gate's (no access layer of
    // menger's in it).
    // SV-6: rhx refused unless --ui-allow-rhx.
    // NOTES-2: and what `ui.author` is given, when it is `svelte/1`, in
    // `--ui-svelte-compiler`'s — the authors' alone (`svelte_authoring`): a
    // deploy's push is taken as it always was, its modules as given. menger's
    // own bundle holds components past one compile's fuel, so compiled at
    // every push (`svelte_compiling`) no deploy would be taken.
    // NOTES-4: the bundle `notes` kept where none is, before anything is
    // served; the notes service asks the ui store what a version holds.
    // NOTES-8: only on a menger that can author a `svelte/1` component (an
    // author key and the Svelte module) — nothing else is ever written into
    // it, and a menger that cannot author keeps no version nobody pushed.
    if ui.author.is_some() && ui.svelte.is_some() {
        match crate::notes_bundle::seed(&ui.store) {
            Ok(seeded) => tracing::info!("ui:        {seeded}"),
            Err(e) => tracing::error!("the bundle {} was not kept: {e}", crate::notes_bundle::BUNDLE),
        }
    }
    let notes_components = Arc::new(crate::notes_bundle::UiComponents(Arc::clone(&ui.store)));
    let ui = UiActivation::new(ui.store, ui.signers).compiling(ui.compiler).svelte_authoring(ui.svelte).allowing_rhx(ui.allow_rhx).manifest_max(ui.manifest_max).authoring(ui.author).registry(ui.registry.as_deref());
    // PKG-7: an address the ui service did not take (the binary refuses one
    // at start; a library's caller hears it here) leaves every add refused.
    if let Some(why) = ui.registry_refused() {
        tracing::error!("ui packages: {why}");
    }
    // FRAME-5: the gate's grants generation moves with the store's count, so
    // a watch held by the gate (`ui.watch`) hears `members.*` too.
    let generation = grants_generation(&store);
    let seam = ui.seam().clone();
    // V2-24: `media` beside them — the images a body shows, over its own
    // file; whose a ticket is, it asks `tickets` through its seam.
    // V2-31: every byte the media service takes, fetches or serves is asked of the quota service.
    let media = media.metered(access.meter());
    let media = MediaActivation::new(media.store).with_max_upload(media.max_upload).with_remote(media.remote).with_allowance(media.allowance);
    let media_seam = media.seam().clone();
    // V2-29: `notes` beside them — notes, over their own file; who may is
    // the gate's word on a note's organization, asked through its seam.
    // V2-31: every change a note takes is reserved against its writer's allowance.
    notes.store.set_quota(Arc::new(crate::quota_allowance::NotesMetered(access.meter().clone())));
    let notes = NotesActivation::new(notes.store);
    let notes_seam = notes.seam().clone();
    let threads = menger_notes::ThreadsActivation::new(notes.store().clone(), notes_seam.clone());
    notes_seam.attach_components(notes_components);
    // V2-31: `quota` beside them — every principal's usage per source, over
    // its own file; what it knows of teams and stores it asks through its
    // seam, and the tickets service reserves through the meter it is given.
    let quota = QuotaActivation::new(quota.ledger, quota.disk);
    let (quota_seam, meter) = (quota.seam().clone(), QuotaSeam::default());
    menger_quota::upkeep(quota.clone());
    // CODE-2: `code` beside them — a public GitHub repository's commits,
    // fetched once and kept in its own file; every new byte reserved for
    // the fetcher through the quota service, credited when it goes.
    let code = code.metered(access.meter());
    let code = CodeService::new(code.store).with_github(code.github).with_max_bytes(code.max_bytes).with_allowance(code.allowance);
    let code = CodeActivation::new(Arc::new(code));
    // LOGS-2: `logs` beside them — a typed table per log, over its own file;
    // a log's reach is its ticket's, asked of `tickets` through its seam as
    // the caller; every kept entry reserved for its writer through the quota service.
    let logs = logs.metered(access.meter());
    let logs_seam = menger_logs::Seam::default();
    let logs = LogsActivation::new(Arc::new(LogsService::new(logs.store, Arc::new(logs_seam.clone())).with_allowance(logs.allowance)));
    // ACCESS-77: the record of every call, in its own file (menger_tickets_api::audit).
    let audit_path = default_audit_db_path(db_path);
    let retention = AUDIT_RETENTION_DAYS.load(std::sync::atomic::Ordering::Relaxed);
    let audit = Audit::open(&audit_path, retention).map_err(|e| anyhow::anyhow!("{}: {e}", audit_path.display()))?;
    tracing::info!("record of calls: {} (reads kept {retention} days)", audit_path.display());
    // The service's audit sink: plexus's stream of gate records, traced on
    // `plexus::audit` as before and kept in that file (menger_tickets_api::audit::AuditStream).
    let audit_stream = AuditStream::new(Arc::clone(&audit));
    let mut service = DynamicHub::new("menger")
        .with_audit_sink(audit_stream.clone())
        .register(tickets)
        .register(ui)
        .register(media)
        .register(threads)
        .register(notes)
        .register(StudyActivation::new(study, notes_seam.clone()))
        .register(quota)
        .register(code)
        .register(logs)
        .register(SharesActivation::new(shares.store, shares.seam.clone()))
        // ORG-4: `orgs` beside `members` — the organizations, and their making.
        .register(OrgsActivation::with_access(Arc::clone(&store), access.clone()))
        .register(MembersActivation::new(Arc::clone(&store), access.clone()))
        .register(AuditActivation::new(Some(Arc::clone(&audit)), Arc::clone(&store), access.clone()))
        .register(ViewsActivation::new(Arc::clone(&store), access.clone(), Some(Arc::clone(&audit))))
        // IDENTITY-37: a signed-out connection is `anonymous` to whoami too.
        // ACCESS-77: over the store, whose members `session.view_as` finds.
        .register(SessionActivation::offering(offers, access.clone()).over(Arc::clone(&store)));
    // POLYGLOT-5: each `--child`, mounted like any activation — before the
    // gate, so its roles are in `declared_roles` and the book seeds them.
    for child in children {
        let name = child.name().to_string();
        if service.list_activations_info().iter().any(|a| a.namespace == name) {
            anyhow::bail!("--child {name}: `{name}` is one of menger's own activations; mount the child under another name");
        }
        service = service.register(child);
    }
    // AUTH-7: the gate reads the same book the methods ask; the roles the
    // activations declare are what a role holds until an admin edits it.
    let book = access.book();
    service = service
        .with_auth(AuthSetup::new(backend, book.clone(), book.clone(), book.clone()).with_generation(generation))
        .with_signed_in_grants(SIGNED_IN_GRANTS);
    if let Some(url) = resource_metadata {
        service = service.with_resource_metadata(url);
    }
    // MACRO-20: `declared_roles` holds the children's too, each grant
    // under its path (`tickets.commits.link`).
    book.seed(service.declared_roles());
    let service = Arc::new(service);
    // ACCESS-77: the doors find the record by the service (crate::audit_calls).
    // A view signed out by `auth.logout` (plexus-core's own method) ends as
    // `session.logout` ends it.
    let ender = Arc::clone(&store);
    let end_view: crate::audit_calls::EndView = Arc::new(move |view: String| {
        let store = Arc::clone(&ender);
        tokio::spawn(async move {
            let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
            if let Err(e) = store.end_view(&view, at).await {
                tracing::error!(target: "menger::view_as", view, "a view signed out by auth.logout was not marked exited: {e}");
            }
        });
    });
    crate::audit_calls::keep(&service, &audit_stream, Some(end_view));
    // UI-7, FRAME-5: the ui service asks the services a manifest names
    // (`tickets`) through this service, as the server's own caller (its full
    // view, whoever pushes).
    seam.attach(&service, access.system_caller());
    // V2-24: the media service asks `tickets.may` through this service, as
    // the caller it serves (its permit is the tickets service's word).
    media_seam.attach(&service);
    // V2-29: the notes service asks the gate and `orgs.list` through it.
    notes_seam.attach(&service);
    // LOGS-2: the logs service asks `tickets.get` and `tickets.may` through
    // it, as the caller it serves (a log's reach is its ticket's).
    logs_seam.attach(&service);
    // NOTES-22: the shares service asks who may as its caller, and reads what is public as the server.
    shares.seam.attach(&service, access.system_caller());
    // V2-31: the quota service asks `members` and the stores through this
    // service as the server's own caller; the tickets service's writes
    // reserve through the meter, asking `quota.*` the same way.
    quota_seam.attach(&service, access.system_caller());
    meter.attach(&service, access.system_caller());
    access.meter().attach(Arc::new(meter));
    Ok(service)
}

/// FRAME-5: menger's grants count handed to the gate — a
/// [`GrantsGeneration`] for the call gate (`AuthSetup::with_generation`)
/// that moves every time the store's count does (`Store::grants_moved`: a
/// grant, a revoke, a team or an organization changed, a role's grants
/// edited, through `members.*` or `auth.*` alike). A watch the gate holds —
/// the framework's `ui.watch` — is asked again on every move. The gate's own
/// moves (`auth.logout`) count in it too. The forwarder holds the channel,
/// never the store, and ends with it.
fn grants_generation(store: &Arc<Store>) -> GrantsGeneration {
    let generation = GrantsGeneration::new();
    let mut moved = store.grants_moved();
    moved.mark_unchanged();
    let forward = generation.clone();
    tokio::spawn(async move {
        while moved.changed().await.is_ok() {
            forward.bump();
        }
    });
    generation
}

/// ACCESS-24 (ACCESS-4 C2): the grants open mode planted — every stored
/// grant and team membership signed `--admin` that none of `admins` (this
/// start's `--admin`) accounts for — removed, once per database and durably
/// ([`Store::purge_open_grants`]), each one logged. A purge that fails
/// stops the start: a planted grant is never served.
async fn purge_planted(store: &Store, system: &System, admins: &[String]) -> anyhow::Result<()> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    match store.purge_open_grants(system, admins, now).await {
        Ok(OpenPurge::Done { at }) => tracing::debug!("ACCESS-24: grants planted while open were purged at {at} (unix)"),
        Ok(OpenPurge::Ran { removed, kept }) => {
            for r in &removed {
                tracing::warn!("ACCESS-24: removed, planted while open: {r}");
            }
            for k in &kept {
                tracing::info!("ACCESS-24: kept, an --admin accounts for it: {k}");
            }
            tracing::info!("ACCESS-24: grants planted while open purged — {} removed, {} kept (recorded in open_purge)", removed.len(), kept.len());
        }
        Err(e) => anyhow::bail!("ACCESS-24: the purge of grants planted while open failed ({e}); refusing to serve them"),
    }
    Ok(())
}

/// V2-41: every person accepted — holding a grant, or an `--admin` — given
/// an organization of their own when they have none
/// ([`Store::ensure_personal_orgs`]); the first start of this build is the
/// backfill. One that fails stops the start, as any write at open does.
async fn personal_orgs(store: &Store, system: &System, admins: &[String]) -> anyhow::Result<()> {
    match store.ensure_personal_orgs(system, admins).await {
        Ok(made) if made.is_empty() => {}
        Ok(made) => tracing::info!("V2-41: {} personal organization(s) made for people accepted before: {}", made.len(), made.iter().map(|o| o.as_str()).collect::<Vec<_>>().join(", ")),
        Err(e) => anyhow::bail!("V2-41: the personal organizations could not be made ({e})"),
    }
    // ACCESS-79: and each owner who holds less than admin on theirs is
    // given admin — the first start of this build moves everyone.
    match store.ensure_owners_admin(system).await {
        Ok(raised) if raised.is_empty() => {}
        Ok(raised) => tracing::info!("ACCESS-79: {} owner(s) made admin of their own organization: {}", raised.len(), raised.iter().map(|o| o.as_str()).collect::<Vec<_>>().join(", ")),
        Err(e) => anyhow::bail!("ACCESS-79: the owners could not be made admin of their own organizations ({e})"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// V2-24: the media file is beside the tickets file, never the same file.
    #[test]
    fn the_media_db_is_beside_the_tickets_file_never_it() {
        for tickets in ["/var/lib/menger/tickets.db", "/tmp/x/local.db", "/tmp/x/media.db.d/tickets.db"] {
            let tickets = Path::new(tickets);
            let media = default_media_db_path(tickets);
            assert_eq!(media, tickets.parent().unwrap().join("media.db"), "{}", tickets.display());
            assert_ne!(media, tickets);
            assert_ne!(media, default_ui_db_path(tickets), "nor the ui file");
        }
        let tickets = Path::new("/tmp/x/media.db");
        let media = default_media_db_path(tickets);
        assert_ne!(media, tickets);
        assert_eq!(media.parent(), tickets.parent(), "still beside it");
    }

    /// V2-29: the notes file is beside the tickets file, never it, nor the ui or media file.
    #[test]
    fn the_notes_db_is_beside_the_tickets_file_never_it() {
        for tickets in ["/var/lib/menger/tickets.db", "/tmp/x/local.db", "/tmp/x/notes.db.d/tickets.db"] {
            let tickets = Path::new(tickets);
            let notes = default_notes_db_path(tickets);
            assert_eq!(notes, tickets.parent().unwrap().join("notes.db"), "{}", tickets.display());
            assert!(notes != tickets && notes != default_ui_db_path(tickets) && notes != default_media_db_path(tickets));
        }
        let tickets = Path::new("/tmp/x/notes.db");
        let notes = default_notes_db_path(tickets);
        assert_ne!(notes, tickets);
        assert_eq!(notes.parent(), tickets.parent(), "still beside it");
    }

    /// V2-31: the quota file is beside the tickets file, never the same file.
    #[test]
    fn the_quota_db_is_beside_the_tickets_file_never_it() {
        for tickets in ["/var/lib/menger/tickets.db", "/tmp/x/local.db"] {
            let tickets = Path::new(tickets);
            let quota = default_quota_db_path(tickets);
            assert_eq!(quota, tickets.parent().unwrap().join("quota.db"));
            assert_ne!(quota, default_media_db_path(tickets));
            assert_ne!(quota, default_ui_db_path(tickets));
        }
        let tickets = Path::new("/tmp/x/quota.db");
        assert_ne!(default_quota_db_path(tickets), tickets);
    }

    /// UI-3: the ui file is beside the tickets file, never the same file.
    #[test]
    fn the_ui_db_is_beside_the_tickets_file_never_it() {
        for tickets in ["/var/lib/menger/tickets.db", "/tmp/x/local.db", "/tmp/x/ui.db.d/tickets.db"] {
            let tickets = Path::new(tickets);
            let ui = default_ui_db_path(tickets);
            assert_eq!(ui, tickets.parent().unwrap().join("ui.db"), "{}", tickets.display());
            assert_ne!(ui, tickets);
        }
        // A tickets file that is itself named ui.db: still never the same file.
        let tickets = Path::new("/tmp/x/ui.db");
        let ui = default_ui_db_path(tickets);
        assert_ne!(ui, tickets);
        assert_eq!(ui.parent(), tickets.parent(), "still beside it");
    }

    /// SCRATCH-NAMES: beside a tickets file a data directory's name does not
    /// name (`/tmp/menger-X.db`), every other file is named after it, never
    /// shared with a server whose database sits in the same directory, never
    /// one another nor the tickets file; its media's blobs too. Beside
    /// `tickets.db` and `local.db` (prod, test, the image, the local start)
    /// the plain names, as before.
    #[test]
    fn a_scratch_database_names_its_siblings_after_its_stem() {
        let names = |t: &Path| [default_ui_db_path(t), default_media_db_path(t), default_notes_db_path(t), default_quota_db_path(t), default_code_db_path(t), default_logs_db_path(t), default_shares_db_path(t), default_study_db_path(t)];
        let mine = Path::new("/tmp/menger-X.db");
        assert_eq!(names(mine).map(|p| p.display().to_string()), ["/tmp/menger-X.ui.db", "/tmp/menger-X.media.db", "/tmp/menger-X.notes.db", "/tmp/menger-X.quota.db", "/tmp/menger-X.code.db", "/tmp/menger-X.logs.db", "/tmp/menger-X.shares.db", "/tmp/menger-X.study.db"]);
        assert_eq!(default_media_blob_dir(&default_media_db_path(mine)), Path::new("/tmp/menger-X.media.blobs"));
        assert_eq!(default_code_blob_dir(&default_code_db_path(mine)), Path::new("/tmp/menger-X.code.blobs"), "CODE-2: and its code's");
        assert_eq!(sessions_file(mine), Path::new("/tmp/menger-X.sessions.jsonl"), "as its sessions are");
        let theirs = names(Path::new("/tmp/menger-Y.db"));
        assert!(names(mine).iter().all(|p| !theirs.contains(p)), "two servers in /tmp share no file");
        for t in ["/tmp/x/ui.db", "/tmp/x/media.db", "/tmp/x/notes.db", "/tmp/x/quota.db", "/tmp/x/code.db", "/tmp/x/logs.db", "/tmp/x/study.db", "/tmp/x/t", "rel.db", "/tmp/x/menger-X.media.db"] {
            let t = Path::new(t);
            let all = names(t);
            assert!(all.iter().all(|p| p != t && p.parent() == t.parent()), "{}: beside it, never it", t.display());
            assert!((1..all.len()).all(|i| !all[..i].contains(&all[i])), "{}: never one another", t.display());
        }
        assert_eq!(default_media_db_path(Path::new("/tmp/x/t")), Path::new("/tmp/x/t.media.db"), "a file with no extension: its whole name");
        // The data directory's names keep the plain layout, and its blobs.
        for dir in ["/var/lib/menger", "/home/u/.local/share/menger"] {
            for name in DATA_DIR_DB_FILES {
                let t = Path::new(dir).join(name);
                assert_eq!(names(&t).map(|p| p.file_name().unwrap().to_str().unwrap().to_string()), ["ui.db", "media.db", "notes.db", "quota.db", "code.db", "logs.db", "shares.db", "study.db"]);
                assert_eq!(default_media_blob_dir(&default_media_db_path(&t)), Path::new(dir).join("media/blobs"));
                assert_eq!(default_code_blob_dir(&default_code_db_path(&t)), Path::new(dir).join("code/blobs"));
            }
        }
        // A media file the flag names keeps the blobs where they were.
        assert_eq!(default_media_blob_dir(Path::new("/srv/images/media.db")), Path::new("/srv/images/media/blobs"));
        assert_eq!(default_media_blob_dir(Path::new("/srv/images/pictures.db")), Path::new("/srv/images/media/blobs"));
    }

    /// UI-15: the channel follows the environment's name for test and prod,
    /// and is the default — the plain `live` row — anywhere else.
    #[test]
    fn the_ui_channel_is_the_environments_or_the_default() {
        assert_eq!(default_ui_channel(Some("test")), "test");
        assert_eq!(default_ui_channel(Some("prod")), "prod");
        assert_eq!(default_ui_channel(Some("staging")), "default");
        assert_eq!(default_ui_channel(None), "default");
        assert_eq!(plexus_ui_service::live_pointer(default_ui_channel(None)), "live");
        assert_eq!(plexus_ui_service::live_pointer(default_ui_channel(Some("prod"))), "live:prod");
    }
}
