# menger

A plan is a program whose leaves are prose. menger is a Plexus RPC
ticketing service and the seed of a Plexus-native reactive web framework.
This is **v2**: the tickets service, the ui service, the media service, the notes service, the quota service, the code service and the logs service, nothing else.

v1 is tag `v0.0.1`; v2 cut its chats, comments, deployments, themes, v1's notes, assignees and components, the Leptos app (trunk) and the frames' SDK (sdk-codegen), mockups and the diagrams service — read v1 there, never here. Media came back as a service of its own (V2-24, `media/`), and a body's pages as sandboxed frames (EDITOR-14, COMPS-3: `ui/src/m-mockup.svelte`, `m-live.svelte` and `m-page.svelte`, real Svelte: `svelte/1`, on plexus-ui's frames, COMPS-2).

README.md is the reference: the services and their methods ("Surface"),
the flags ("Run" → Every flag), the rules each ticket set down. This file is
what an agent working in the repository needs on top of it.

## Commands

```sh
cargo test -p menger-tickets-api --test cut       # a selection: a crate and a filter, never the workspace per ticket
# a development server: its own ports and its own database, never prod's —
# the build with login (DIST-26) and a login provider (ACCESS-24)
PLEXUS_NO_REGISTRY=1 cargo run --features login -- start --port 4460 --shell-port 4461 --data-dir /tmp/menger-dev \
  --db-path /tmp/menger-dev.db --auth-provider key --admin "$(synapse _key show builder)"   # its every file named after menger-dev (below)
synapse -P 4460 _login menger --key builder --as builder   # once per server start
synapse -P 4460 menger tickets health
synapse -P 4460 menger ui versions
scripts/agents-commands.sh 4460   # every synapse command in this file, run against that server
cargo run --features login -- stop --data-dir /tmp/menger-dev   # the dev server, stopped (its log: /tmp/menger-dev/menger.log)
```

**`menger start` runs in the background and is the one way the binary
starts a server** (DIST-29; owner, 2026-11-20: "update the menger cli to
start menger in the bg by default", "just `menger` is equal to `menger
--help` and to start requires `menger start`"; `src/background.rs`). It
returns once the server listens, with the banner; the server logs to
`menger.log` in its `--data-dir` and is found again there by `menger status`
and stopped by `menger stop` (SIGTERM, never a pid that is not that data
directory's menger). Bare `menger` is `--help`; flags with no command start
nothing and exit 2, naming the line with `start`. **Anything that runs
menger as its child or under a supervisor runs `menger start
--foreground`** (or sets `MENGER_FOREGROUND=1`): `deploy/launch/run-menger`,
the image and the unit, `deploy/pipeline`, every test's `Command`
(`tests/background.rs` holds the background itself, both builds), the
scripts, perf and the scale harness. A dev server started in the
background names its own `--data-dir`, or its `local.json` and log land in
the default one.

**The default build has no login; login is a build feature** (DIST-26;
owner, 2026-11-18: "we need a passwordless menger to be a possible flag for
the binary to be built with (not sure if that's possible) but we need the
default menger binary to not be built with login"). `cargo build -p
menger`, `cargo install menger` and the binstall archive serve this machine
alone and answer every request with no credential — a page, a socket, `/mcp`
— as the **local admin** (a key made in its data directory,
`~/.local/share/menger/local.key`; the database `local.db`, never
`tickets.db`); a credential presented is checked as before. It refuses at
start, binding nothing, every flag that needs a login or a reach beyond
loopback (`src/cli.rs`, `LOGIN_FLAGS`; `first_run::open_mode`), naming
`cargo install menger --features login`, and its shell refuses another
site's request and a forwarded one, 403 (`shell::foreign`). **With
`--features login` there is no open mode** (ACCESS-24): `menger start` with no
flags (DIST-14) runs on loopback as the local admin who signs in by a
one-time link printed at start (`menger login` prints another; `--open`
opens it). Everything that runs menger with a provider is the build with
login: a dev server (`cargo run --features login`, `key` with your key as
`--admin`, above, on its own ports and database), `deploy/pipeline build`
(`RELEASE`: `features: login`), and the tests — `cargo test` turns `login`
on for the crate (its dev-dependency on itself), `tests/support` starts
every server under `key` with a fixture key as `--admin`, and
`tests/first_run.rs` runs the no-flags start with login on a temp HOME.
`tests/open.rs` tests the default build as itself, through the tests' own
binary `menger-open` (`cli::main(Build::Open)`).

**`menger start` is that start by name, and its banner says how an agent
adds menger** (DIST-21, `src/start.rs`): without login (DIST-26) by URL,
`mcp:   claude mcp add --transport http menger http://127.0.0.1:<shell>/mcp`,
under a `who:` line saying anyone on this machine reaches it as its admin;
with login, `mcp:   claude mcp add --scope user menger -- menger mcp`. `menger mcp` is MCP on stdio — the bridge `/mcp` is —
over the local menger's WebSocket as the local admin, a fresh key proof per
connection signed with `local.key`; nothing is opened and no token is
printed. Started `--foreground` on a terminal, a `keys:` line follows the banner (`o` opens the
app, `a` runs the line); stdin is never read anywhere else. Whether `/mcp`
itself answers with no credential on loopback (DIST-23) the owner decided
on 2026-11-18 for the default build alone: there it does, as the local
admin (DIST-26); with login it never does.

**A binary may carry the UI** (DIST-19): `build.rs` includes `embed/ui.tar`
when `scripts/embed-ui` has put it there (or the file `MENGER_UI_BUNDLE`
names), and at start `src/embedded_ui.rs` makes that bundle live where
nothing is, or where the live version is an earlier binary's seed — never
over a version somebody pushed, rolled back to or authored. The published
crate ships it (run `scripts/embed-ui` before `cargo publish -p menger
--allow-dirty` — the bundle is ignored by git, which cargo calls dirty); a
checkout, the tests and the pipeline's releases carry none, so their
`/app/` is the placeholder until a push. `embed/ui.tar` is never committed.

**The archive `cargo binstall menger` downloads** (DIST-22) is
`scripts/package --container rust:1-bullseye --check --binstall`: one
stripped binary carrying the UI, `dist/release/menger-<target>-v<version>.tar.gz`,
named as `[package.metadata.binstall]` says (`scripts/tests/package` holds
the names). It builds and packs and nothing else. **Publishing to
crates.io, a `v<version>` tag, a GitHub release and its assets are the
owner's, each on its own word** — `deploy/release/README.md` has the order;
never run one because the archive is ready.
**A release's archive comes from hyperforge's `menger-release` pipeline**
(DIST-25; `.hyperforge/pipelines.toml`), never a GitHub workflow (owner,
2026-11-12): `ci menger-release start` builds the tag `v<version>` from a
throwaway worktree (`scripts/package --at`), and `trigger --run N --stage
attach` — the owner's word — uploads it. It builds this machine's target
alone.

`menger start` or `cargo run -- start` with no ports and no `--data-dir`
takes prod's ports (4455–4456, or the next free ones) and the default data
directory, `~/.local/share/menger` — prod's directory on this machine; it
writes `local.key`, `local.json`, `menger.log` and `once/` beside prod's
file. Never run it that way here. (Bare `menger` or `cargo run` prints the
help and starts nothing.) A dev server's `--db-path` names all its
files (SCRATCH-NAMES): beside a database not named `tickets.db` or
`local.db`, the ui, media, notes, quota, code and logs files carry its stem —
`/tmp/menger-dev.db` → `/tmp/menger-dev.ui.db`, `.media.db`, `.notes.db`,
`.quota.db`, `.code.db`, `.logs.db`, `/tmp/menger-dev.media.blobs/`,
`/tmp/menger-dev.code.blobs/` — so throwaways in `/tmp` share
none, and `scripts/cleanup-gate.sh dev` takes every one; a flag that names a
file still wins. A file in `/tmp` named plainly (`/tmp/ui.db`,
`/tmp/media.db`) is no gate's, and the gate refuses it.

**`scripts/agents-commands.sh PORT`** (V2-8) runs every `synapse` command
in this file — each line of a fenced `sh` block, and each inline
`synapse … menger …` span — against a throwaway, its address rewritten, and
says `ok` or `FAIL` for each, then `N ok, M failed`. `--list` prints them.
A command written here must run as written; one whose precondition a
throwaway cannot meet is prose.

**tether** (`tether/`, TETHER-7) is menger's local side as a Plexus RPC
tool of its own, with substrate imported as a crate and called in memory
(plexus-core's `HubTransport`, LOCAL-6). It is its **own cargo workspace**
— substrate's sqlx and menger's rusqlite link two `libsqlite3-sys` — so
`cargo test` here does not cover it: `cd tether && cargo test`.

Every listener answers only its own names (ACCESS-25): `127.0.0.1:<port>`,
`localhost:<port>`, `--public-url`'s host, and each `--allowed-host`; any
other `Host` is refused 421. Beyond loopback menger — the build with login
alone (DIST-26) — is one https origin (ACCESS-30): `--bind`, `--public-url
https://…`, `--trusted-proxy` for the edge. README "Run".

## What v2 is

**menger is a tenant of the framework** (FRAME-7): the stored-UI framework
is plexus-ui — the ui service, the compiler, the engine, the routes a
tenant mounts, the `plexus-ui` tool and the contract — and menger links it
as any Plexus service may, **by published version** (V2-47): its own code is
`tickets-api/`, `src/` and the components in `ui/`, nothing of the
framework's. The framework's repository is read at the tag of the version
menger takes, `plexus-ui-v<version>`, the checkout `scripts/plexus-ui-src`
prints (cloned once into `~/.cache/plexus-ui`); `../plexus-ui` below means
that checkout. A plexus-ui change ships through `scripts/plexus-ui-release
VERSION --ui DIR` — publish, tag, and menger's bump, one step.

**The services registered** (`src/builder.rs`, one process): `tickets`
(children `commits`, `filters`, `inputs`, `nav`, `revisions`, `subtasks`, `work`),
`members` (child `teams`), `orgs`, `session`, `auth`, `ui`
(child `slots`), `media` (V2-24: `media/`, `menger-media` — images by
sha256 in `media.db`, `--media-db-path`; V2-77: `media.open_uploads` lists the signed-in caller’s unfinished uploads. An editor cancels their own with `media.cancel`. An admin of `*` may list everyone’s and cancel another person’s upload by naming its owner. The `canceled` event names the upload owner in `principal`. The server logs the actor, owner, upload ID, file name and size), `notes` (V2-29, NOTES-3: `notes/`,
`menger-notes` — notes as Yjs CRDTs in `notes.db`, `--notes-db-path`;
who may is the gate's word on the note's organization, asked through
its seam; the editor writes it at `#/note/:id`, and `#/doc/:id` opens the
same note; the docs service renamed, what it kept moved at the first start
by `src/notes_move.rs`; NOTES-5: an agent follows a note as text, `notes
watch --id X --text true`, and leaves marks on it without writing it —
`notes mark`, `unmark`, `marks`, a range anchored as a question's is
(`notes/src/marks.rs`), underlined on the page by `ui/src/note-margin.svelte` (real
Svelte, `svelte/1`) beside the questions' ranges; a mark may place a
component of a kept version under its passage (`component`, `version`,
`props`, asked of the ui service through the seam a slot's fill uses), its
props patched by `notes mark_props` — README "`notes`"), and `quota` (V2-31: `quota/`, `menger-quota` —
every principal's allowance per source in `quota.db`, `--quota-db-path`;
every storing write reserved through its seam; V2-76: `media.uploads` counts live `media.bytes` reservations and resolves its cap by principal, team or default. An admin of `*` sets it to 0–16 with `quota.set`; V2-70: a point a day per
principal and source kept as history, `quota.history`, backfilled by the
recount and charted on `#/usage` — README "`quota`"), and `code` (CODE-2:
`code/`, `menger-code` — a public GitHub repository's branch or tag resolved
to a commit by git's own listing, the commit's whole tree fetched once from
codeload and kept, its files by sha256 under `--code-blob-dir` and its tree
in `code.db`, `--code-db-path`; `tree` and `read` answer from what is kept
and ask GitHub nothing; every new byte reserved for the fetcher as
`code.bytes`, the store held under `--code-max-bytes` — README "`code`";
`code kept` lists what is kept: `synapse -P 4460 menger code kept`). A test
points it at a local stand-in with the hidden `--code-github-at IP:PORT`. And `logs` (LOGS-2: `logs/`,
`menger-logs` — a typed table per log made from a JSON Schema, a table a
log in `logs.db`, `--logs-db-path`; a log tied to a ticket by its uid and
taking its reach, asked of `tickets.get` and `tickets.may` through its seam
as the caller; entries checked and kept with the envelope the server writes,
each append reserved for its writer as `logs.bytes` — README "`logs`";
`logs list` names the logs you can see: `synapse -P 4460 menger logs list`). A service reaches another as a
client, through plexus-core's `HubTransport::as_(service, caller)` — the ui
service's seam (`../plexus-ui/service/src/seam.rs`) asks each service a
component's `uses` names (`tickets`) as the server's own caller; the media
service's (`media/src/seam.rs`) asks `tickets.may { id, role }` **as the
caller** before it keeps an image for a ticket, so the tickets service
decides by the caller's reach — through the same route and gate a socket
reaches; neither opens the tickets file. A body shows an image as
`![alt](media:<hash>)`; the page draws it from the shell's `/media/<hash>`.

**The tickets service** is v1's core and nothing else: the cache
(`tickets-api/src/store/`), the cells and the lens over Roaring bitmaps, the
kept tree, the stored derived state (form 18), FTS5 search, questions
(`tickets inputs`) and the queue (V2-20; README "Questions and the queue"), the filter
language. `tickets-api/tests/cut.rs` holds the cut: no module of a service
that went, no flag for one, and README and this file naming none of them.

**The ui service** (UI-3, UI-7, UI-9) is the framework's (FRAME-5):
`plexus-ui-service` (plexus-ui's `service/`), by published version, with no
menger type in it — its caller the one plexus-core's gate admitted, its
`ui.watch` held by the gate's grants generation (menger hands the store's
count to the gate, `AuthSetup::with_generation` in `src/builder.rs`), its
routes (`plexus_ui_service::routes::UiRoutes`) mounted on menger's shell
(`src/shell.rs`) with menger's session, stamps, policy and placeholder. It
keeps the UI's versions by content hash in its own file and serves
whichever the live pointer names at `/app/`:

- `ui push` — a bundle (a tar, base64), its manifest and an Ed25519
  signature over the bundle's sha256; compiled in the compiler module
  (when `--ui-compiler` names one), each component's `uses` linted against the service it names (the contract: the hash of the services named), and
  stored and made live in one transaction. `ui rollback --to <hash>`,
  `ui versions`, `ui preview [--version]`, `ui watch`.
- **Sections**: `ui slots list | set | clear` — what component fills each
  slot of each layout, over the live manifest's defaults. **A page composed
  from bundles** (FRAME-15): a bundle pushed with `--no-live` (`ui.push
  { live: false }`) is kept and made live by nothing — a bundle of
  components alone, with no `index.html`, can only be kept that way; a
  section is set to one of its components by hash (`--version`) or by
  the bundle's name (`--follow NAME`, the `name` the tool's `build --name`
  writes in the manifest), and a follower moves with every push carrying
  that name, said as `slot_changed`; a set by version, or a clear, ends
  the following. `../plexus-ui/CONTRACT.md` "A page composed from bundles"
  has the rules.
- **Its flags**: `--ui-db-path` (`MENGER_UI_DB_PATH`; default `ui.db` beside
  the database, `<stem>.ui.db` beside one not named `tickets.db` or
  `local.db`), `--ui-signer` (`MENGER_UI_SIGNERS`, `;`-separated 64-hex
  public keys; none: every push refused `no_signer`), `--ui-compiler`
  (`MENGER_UI_COMPILER`, `dist/ui-compiler.wasm`; without it a push stores
  the trees as given and says `compiled: false`), `--ui-svelte-compiler`
  (NOTES-2: `MENGER_UI_SVELTE_COMPILER`, `dist/svelte-compiler.wasm` — what
  `ui.author` compiles `svelte/1` in; without it a `svelte/1` source is
  refused `no_compiler`; a push is never compiled in it).
- **Who may**: `versions`, `watch` and `slots list` a viewer's; `push` the
  `deployer`'s (V2-7: the pipeline key); `rollback`, `preview`, `slots set`
  and `slots clear` the admin's (`../plexus-ui/service/src/activation.rs`).

```sh
synapse -P 4460 menger ui slots list --layout board-layout
synapse -P 4460 menger ui slots set --layout board-layout --slot nav --component nav-flat
synapse -P 4460 menger ui slots clear --layout board-layout --slot nav
synapse -P 4460 menger ui preview
synapse -P 4460 menger ui watch          # open-ended
```

**The UI's source** is `ui/` — `index.html` (the page's frame alone),
`theme.toml` (the tokens, FRAME-30: the bundle's `theme.css`), `routes.json`, `slots.json`,
`src/*.svelte` — each component real Svelte (`svelte/1`, FRAME-13), carrying its look in a `<style>` on the tokens — compiled at
build by `../plexus-ui`'s tool (real Svelte's compiler in Node, one ES module per component and the bundle's one runtime)
and drawn by its `plexus-ui-engine` (UI-6, UI-10: the host, `live()`, hot-swap on `ui.watch`,
sections, the sanitized `{@html markdown()}`). SV-4: rhx (`rhx/1`, Rhai in markup, which
`plexus-ui-compiler` compiles) is retired from menger's UI — its 34 sources are kept in `ui/retired-rhx/`, never built. The contract between them is
`../plexus-ui/CONTRACT.md` (it was ticket **UI-4** on the tracker); README
"The component contract" has the bundle's layout. The two crates and the
tool that builds, signs and pushes a bundle — `plexus-ui` (FRAME-8) — are
plexus-ui's (FRAME-3), built from the checkout `scripts/plexus-ui-src` names
(V2-47) into this checkout's target by the lines below.

```sh
"$(scripts/plexus-ui-src)"/scripts/ui-compiler-wasm.sh dist/ui-compiler.wasm   # (rustup's wasm32-unknown-unknown)
scripts/plexus-ui build ui -o dist/ui.tar            # the bundle a deploy pushes (scripts/plexus-ui --help)
```

A change to `ui/src` is checked in Chromium by `tests/pages_browser.mjs`
(through `scripts/ui-throwaway.mjs`); a change to the engine in
`../plexus-ui`, by `npm test` there (the engine alone on a stub socket);
the compiler's golden pairs by `cargo test -p
plexus-ui-compiler --test golden` in `../plexus-ui`.

## Adding a component

**Every frontend change to menger is a plexus-ui runtime component** (owner,
2026-11-10: "I need you to make sure that all frontend changes are plexus-ui
runtime components when I'm asking about changing menger. if they aren't
then that should be raised."). Read
`../menger-skills/menger-modification-conventions/SKILL.md` before changing
anything a person sees: what counts as one, and how a part that cannot be
one is raised to the owner before it is built.

**A chat is the mobile chat** (owner, 2026-12-09, of a thread field an agent
had drawn itself: "the threads input should be the exact one used on mobile.
anytime I ask for a chat interface I want the mobile one"). A thread, a chat
or a field to write to an agent is `ui/src/comment-composer.svelte` (with
`comment-files.svelte`; real Svelte, `svelte/1`), imported whole, never a field of one's own; a
component authored into a named bundle takes both files beside it as
siblings, so the watcher sends them with it.

From an idea to a component on app-test, top to bottom. The dialect is
real Svelte 5 with runes (`svelte/1`, FRAME-13; `ui/src/*.svelte`), the
framework's contract's, plexus-ui's `CONTRACT.md` "svelte/1" (it was UI-4): a
`<script module>` declaring `export const uses = [...]` (every method it
calls, required), a `<script>` that imports `bus` and `live` from
`plexus-ui/host`, takes `$props()` and keeps `$state`, a template of real
Svelte, and one `<style>` on the tokens. Another component is placed by its
bound mark, `import Rows from "plexus-ui:board-rows-sv"` (the host fills
it, any profile); a sibling, real Svelte too, is bundled in, `import Chip from
"./ticket-chip-sv.svelte"`; a layout declares its sections as DOM marks,
`<div data-slot="main" data-filter={filter}></div>` (`board-frame`). The
worked examples are `ui/src/*.svelte` — real Svelte all (svelte/1); rhx
(`ui/retired-rhx/`, SV-4) is retired and never written again.

**1. Write it** — `ui/src/ticket-kids.svelte` (real Svelte, svelte/1), a ticket's children, live (a
new child appears, a status moves, a delete goes):

```html
<script module>
  export const uses = ["tickets.list", "tickets.watch"];
</script>

<script>
  import { live } from "plexus-ui/host";
  import { ticketHref } from "./ticket-links.svelte"; // the link helper (real Svelte)

  let { id } = $props();
  let openOnly = $state(false);
  const kids = live({ snapshot: "tickets.list", params: () => ({ parent: id, summary: true, limit: 200 }),
                      changes: "tickets.watch", key: "id",
                      on: { created: "upsert:ticket", status_changed: "upsert:ticket", deleted: "remove:ids" } });
</script>

<section class="ticket-kids">
  <h2>{id}</h2>
  <button onclick={() => (openOnly = !openOnly)}>open only</button>
  <ul>
    {#each kids.rows as c (c.id)}
      {#if !openOnly || c.status !== "Complete"}<li><a href={ticketHref(c)}>{c.id} {c.title}</a> {c.status}</li>{/if}
    {/each}
  </ul>
</section>

<style>
  .ticket-kids h2 { color: var(--muted); }
</style>
```

`live()` calls the snapshot once and folds the changes stream by `on`; an
`upsert` keeps only rows that match the snapshot's params (`parent` here),
so the list stays its own; `params: () => …` follows the prop. Every method a component calls is its `uses`,
and a push checks each against the running tickets service.

**2. Put it on screen.** A route names a component — `ui/routes.json`,
`"#/kids/:id": "ticket-kids"` (a `:name` segment is a prop) — and a layout's
sections name their defaults — `ui/slots.json`, `layout → slot →
component`. A section's assignment changes on the running service without a
push: `ui slots set` (or the right-click menu on a section), which is how two
versions of one component are swapped (`--version` names the other);
`ui slots clear` puts the default back.

**3. Build.** With the framework's tool, `plexus-ui` (plexus-ui's
`cli/`, FRAME-8; `scripts/plexus-ui` builds it into this checkout's target
and runs it). Once, the compiler module and the engine — what needs cargo;
then the bundle, every time — the components compiled in-process, the
manifest, the tar:

```sh
"$(scripts/plexus-ui-src)"/scripts/ui-compiler-wasm.sh dist/ui-compiler.wasm   # dist/ui-compiler.wasm
scripts/plexus-ui build --prebuild --engine dist/engine           # the engine (wasm32, wasm-bindgen)
scripts/plexus-ui build ui --engine dist/engine -o dist/ui.tar    # the bundle; `--contract HASH` to stamp one
```

A source the compiler refuses names its line (`ui/src/<name>.svelte:LINE:COLUMN:
…`, real Svelte's compiler's words), and nothing is written. `scripts/plexus-ui --help` documents every
command.

**4. See it.** A dev server of the default build — no login (DIST-26), so
your browser opens the banner's address with no sign-in — with your key as
admin (`plexus-ui push` signs in as the key) and as the signer (the signer
is the public key: your principal without `key:`):

```sh
PLEXUS_NO_REGISTRY=1 cargo run -- start --port 4460 --shell-port 4461 --data-dir /tmp/menger-dev \
  --admin "$(synapse _key show builder)" --ui-signer "$(synapse _key show builder | sed 's/^key://')" \
  --ui-compiler dist/ui-compiler.wasm
scripts/plexus-ui push --url ws://127.0.0.1:4460 --service menger --key builder dist/ui.tar
scripts/plexus-ui versions --url ws://127.0.0.1:4460 --service menger --key builder   # `rollback HASH`, `preview HASH` the same way
```

`push` signs in as the key and, with no `--signer`, signs the bundle with
it too (Ed25519 over its sha256; `plexus-ui sign KEYFILE dist/ui.tar`
prints that signature alone). It reads the seed from the key's file
(`~/.plexus/keys/<name>.key`, 0600 — a name or a path goes in argv, never
the seed; a key synapse keeps in the keychain has no file: make one with
`synapse _key new NAME --store file`). The push answers `pushed { version,
live: true, compiled: true }`. Open
`http://127.0.0.1:4461/app/#/kids/KILN-1`; `cargo run -- login --data-dir
/tmp/menger-dev` prints the address, and `cargo run -- stop --data-dir
/tmp/menger-dev` stops it. (Built `--features login`, the same
start prints a one-time sign-in link instead, `menger login` another, and
links `~/.plexus/keys/menger-local.key` to its own key when none is there.)
Every open page hot-swaps on the next push. `scripts/ui-throwaway.mjs` and `tests/pages_browser.mjs`
do all of this from code.

**5. Ship.** Commit the source (`ui/src`, `routes.json`, `slots.json`; `dist/`
is never committed), merge to `v2` with `--no-ff`, and deploy to test —
`deploy/pipeline build --branch v2 --no-gate`, then hyperforge's `ci
menger-app` ("Deploying", "The deploy, step by step"). The deploy builds the bundle and
pushes it as the `pipeline` key, the only signer on app-test; every open page
there hot-swaps to it.

**Or at run time, with no build and no deploy** (NOTES-2): `ui.author` takes
the `svelte/1` source itself, on a menger started with `--ui-svelte-compiler` — every
release is; a dev server names `dist/svelte-compiler.wasm`, which
`"$(scripts/plexus-ui-src)"/scripts/svelte-compiler-wasm.sh dist/svelte-compiler.wasm`
makes (Node 22 and javy, which the script fetches once). The call is `ui
author` with its parameters as a file (`-p @author.json`, before the service
name): `{ "bundle": "notes", "sources": [{ "name": "graph-nodes", "profile":
"svelte/1", "source": "…" }] }`. It answers `authored { version }`, or
`refused` — `compile_failed` naming the component and its line. Name a
`bundle`: a named bundle is never live and keeps its own undo line (`ui
history | undo | redo` with the same `bundle`), and a page draws a component
of it by a mark pinned to the version (`data-component`, `data-version`;
plexus-ui's `CONTRACT.md` "A bound mark"). Without `bundle` the call builds
on the live bundle, and on menger that is refused: `ui.author` compiles
every `svelte/1` source of its base, and menger's own holds one past a
compile's fuel (`spec-outline`). Who may: `ui.author` is the `editor`'s
grant on `*`; on a server whose `editor` role was ever edited the stored
role wins (`auth roles` says what it holds).

**A note's slot** (NOTES-4): a menger that can author a `svelte/1`
component — `--ui-author-key` and `--ui-svelte-compiler` both, as every
release has; NOTES-8: one that lacks either keeps none — keeps the bundle
`notes` from its first start (`src/notes_bundle.rs`: a seed kept `--no-live`
where the pointer `bundle:notes` names none; a deploy never moves it, and
test and prod share it in the one ui store, UI-15), so `ui.author { bundle:
"notes" }` builds on it at once. What it answers fills a note's slot: `notes.fill
--id --component --version` (an editor's of the note; the ui service is
asked whether the version holds the component, else `unknown_version` or
`unknown_component`), and the note's page (`ui/src/note-slot.svelte`, real
Svelte, placed by `editor-screen` on the note's right) draws it by a mark
pinned to that version, its props `note` (the id) and `props` (the slot's
props as JSON text: a mark's props are strings). While it builds, an agent
says `notes.building --step heard|written|compiled [--say] [--failed
true]`; a component keeps its state with `notes.props --patch` (64 KiB),
which reaches every page's mounted component in place. README "`notes`"
has the wire; `tests/pages/slot.mjs` the page (`--group slot`).

## Deploying

menger runs in two environments, both on the Linode as one image through
hypermemetic-infra: **test** is https://app-test.menger.sh and **prod**
https://app.menger.sh (DEPLOY-52). This machine builds the releases and
images and runs the suite; it runs no environment. `deploy/README.md`
defines the pipeline (DEPLOY-1); its "v2: a release with no browser
toolchain" (V2-7) is v2's path:

```sh
deploy/pipeline build --branch v2 --no-gate   # v2's tip → a release (RELEASE says `branch: v2`); no frontend/,
                                              # so the workspace, the plexus-ui tool, the engine, the bundle
                                              # and the compiler module, all on this machine
deploy/pipeline image R                       # RUN-10: the release as an image (IMAGE_STORE=ghcr pushes it)
deploy/pipeline remote test --image ghcr.io/hypermemetic-ai/menger:R
                                              # app-test.menger.sh through infra, the bundle pushed through
                                              # ui.push as the pipeline key, then the smoke
deploy/pipeline suite R                       # the full suite at R's commit, on this machine; marks R passed / failed
deploy/pipeline perf R                        # perf, apart from the suite (owner, 2026-11-12): plexus-bench's counts
                                              # and bench, every scenario against its golden; marks R's PERF,
                                              # which nothing reads to decide a deploy
deploy/pipeline remote prod                   # what test runs → app.menger.sh, only once its suite passed; the owner's
deploy/pipeline local --image menger:R        # RUN-25: the image on 127.0.0.1:4470/4471, a CI throwaway
deploy/pipeline status                        # what test and prod run, and their suites
deploy/pipeline releases                      # every release: its suite, tested?, where it runs
```

- **The release names its branch** (`build --branch B`: B's tip), and is
  **the perf build** (RUN-39: `[profile.perf]`, the one build perf runs and
  releases use; `RELEASE` says `profile: perf`). A tree
  with no `frontend/` builds `cargo build --profile perf -p menger`, the
  `plexus-ui` tool from the tag of the plexus-ui version the tree takes
  (FRAME-8, V2-47: `scripts/plexus-ui-src`; the release carries it as
  `bin/plexus-ui`), the engine (`plexus-ui build --prebuild`), the bundle
  (`plexus-ui build --contract HASH` → `dist/ui.tar`) and
  `dist/ui-compiler.wasm`, all on this machine — no container. The image runs
  with `--ui-db-path`, a `--ui-signer` per key of `MENGER_UI_SIGNERS` and
  `--ui-compiler`.
- **A deploy pushes the bundle**: after a healthy `remote test` (and
  `local`), `plexus-ui push` as the `pipeline` key (a `deployer`; the
  release's own `bin/plexus-ui`), signed by that key; the smoke wants that
  version live. A refused push
  fails the deploy and leaves the version that was live.
- **Every remote test and remote prod records itself on the tracker**
  (DEPLOY-12, DEPLOY-28) as the `pipeline` key, through `deploy/record`; a
  record the tracker does not take waits in
  `~/.local/share/menger-deploy/outbox/` and never fails a deploy. A
  tracker without v1's record method — v2, prod since 2026-11-05 — is
  asked once a run (`deploy/record --probe`, exit 4; DEPLOY-62): nothing is
  sent or queued, the run says once that the deploy is in the pipeline's
  own log, and what waited is set aside in
  `outbox/undeliverable/` (its `README` says why and when), never retried;
  `deploy/pipeline outbox` does the same on asking.
- **Production changes only through `remote prod`**, and only to a release
  that passed test and whose suite passed. A `cargo build` in a checkout
  changes nothing that is serving.
- **Complete means deployed to the lowest environment** (owner,
  2026-10-17; DEPLOY-22): the merge links its commit and leaves the ticket
  In Review; the deploy to test that carries it sets Complete. Work in a
  repository with no environment (`repo@hash`) is Complete at its merge.
- **Test is the builder's, by hand; prod is the owner's.** Nothing deploys
  on its own (owner, 2026-11-10: the deploy runner is fully down): a builder
  merges `--no-ff` (never squash or rebase on merge), links, sets In Review,
  then builds the release, deploys it to test through hyperforge, and runs
  the suite after it; a red suite keeps the release from prod.
- **The deploy, step by step** (owner, 2026-11-15: every deploy goes through
  hyperforge; the `menger-app` pipeline, RUN-25, `.hyperforge/pipelines.toml`,
  `deploy/README.md` "The menger-app pipeline"). The build and the suite are
  not stages of it and are run by hand:
  1. `deploy/pipeline build --branch v2 --no-gate` — it prints the release's
     id, `<time>-<commit>`. **Never skip it**: the pipeline's `build` stage
     packages the newest release that exists and builds none, so a `start`
     with no build before it deploys the release before yours again. A build
     that fails in `menger-build` with a missing file is usually another
     session's build in the same checkout: wait for theirs, and if its
     release already carries your merge, use it.
  2. `ci menger-app start` — a run, N; its `build` stage makes the image.
     `ci menger-app get --run N` must name your release in `build`'s outputs
     before anything is triggered.
  3. `ci menger-app trigger --run N --stage deploy-test`, then `watch --run
     N` until it ends; the smoke is part of the stage. This sets the ticket
     Complete.
  4. `deploy/pipeline suite <release>` — the full suite at the release's
     commit. `deploy/pipeline status` says what test and prod run and each
     suite's result.
  5. `ci menger-app trigger --run N --stage deploy-prod` — **only on the
     owner's word**; it promotes what test runs and refuses a release whose
     suite has not passed. Check `status` first: another session's deploy
     may have put a different release on test since yours.

  Each `ci` command is `synapse -P 44104 lforge-v5 hyperforge ci menger-app
  …`, its answer read from a file (`-o`).
- **A component is built straight into prod** (owner, 2026-11-16: "just
  deploy straight to prod"; "that's the new policy. for many kinds of
  components we prioritize building them directly into prod and testing them
  concurrently"; and: "we do not wait for a [deploy]. we need to get that
  down from taking any time at all to being practically instant. we want to
  iterate directly in prod"). A change that is `ui/src` alone — a
  component's source; no method, no server code, nothing of the shell or the
  page's policy — is built directly, not planned out first (owner, the same
  day: "you don't have to plan it out :) just build it directly into a plexus
  ui componenet"), and waits for no gate, review or suite: `deploy/pipeline
  ui prod` from a checkout at the commit prod's server runs — the bundle
  checked against prod's own server and pushed on prod's socket (owner, the
  same day, of letting prod take pushes itself, not only what test's server
  had accepted: "take the first"), refused `unknown_method` when the tree is
  ahead of that server. Test takes no part, so the two may run different
  releases; `--watch` does it again on every change. Look at it on prod,
  change it, run it again. After each, check that the app still draws — a
  push replaces the whole interface, not one component. Its browser cases run
  beside it and a red one is fixed forward; the interface alone goes back by
  pushing the old source again (`ui rollback --channel prod` is an admin's).
  The source is committed and merged to `v2` in the same pass: the next
  `remote prod` puts prod's pointer back onto what test has live, so only a
  release that carries the change keeps it. `ui` (test) and `ui promote`
  (test's live version onto prod) are still there. Everything else keeps the rules above: a
  release passes test, and `remote prod` is the owner's word. Which kinds
  "many kinds" covers is the owner's to say; the component-only reading is an
  agent's, 2026-11-16.
- **A draft is kept, never pushed live** (STUDIO-37; owner, 2026-11-17: "If
  it's not possible to update the ocomponent in place in a draft then we need
  to add that funcitonality … that should really be what the studio is for.
  showing off multiple different versions of the thing and requesting
  variants with human input"). A change to a component the owner should
  choose among is shown as drafts first. One branch a draft,
  `<TICKET>/draft-<x>`, its one commit over `v2`, kept with `deploy/pipeline
  ui draft prod`: the whole interface with that component, built and checked
  as `ui prod` is, kept on the server and live for nobody. Name it as an
  editor, `ui tag --version <hash> --label "A · …" --tags variant,<tag>` (a
  tag is one lower-case word). The ticket's body shows them: `<ui-variants
  of="<component>" tag="<tag>" ticket="<TICKET>" input="<id>" widths="1040
  390">` over an `<m-input id="<id>" kind="text">`. That draws the live
  component and every draft, each framed from its own version
  (`ui/src/ui-variants.svelte`, real Svelte, `svelte/1`), with *try in the
  app* (`ui.preview`, an
  admin's, their own sessions alone), *choose this* and a field to ask for a
  change; each is an answer to that input, which `tickets await_reply --id
  <TICKET> --input <id>` hears. Queue the ticket for the owner. A draft's
  branch is never merged: the chosen one is, with its cases, and the others'
  tags come off. A component authored alone into a named bundle is not drawn
  there, since that bundle holds no engine.
- 2026-10-29: test runs v2, release `20261029T114133Z-06aeff5`; prod runs
  v1 and is the tracker.

## Reaching the service

Everything menger does is a Plexus RPC method on the `menger` service —
there is no side door. **Read `../menger-skills/reaching/SKILL.md` before
issuing synapse commands**: it is the house's invocation contract (global
options before the service name, params as flags, a list as its flag
repeated or comma-separated, a body as `--body @file.md`).

**The tracker is prod** (RUN-13): https://app.menger.sh, reached as
`synapse --url wss://app.menger.sh/ws --as builder menger tickets health`
after one `_login` there. The tracker runs v1 until v2 is promoted, so
it answers more than this file names; menger-skills `reaching` and `asking`
are its surface. Check work on test as your key there, or on a throwaway —
never on prod:

```sh
synapse --url wss://app.menger.sh/ws _login menger --key builder --as builder
synapse --url wss://app.menger.sh/ws --as builder menger tickets get --id V2-8
synapse --url wss://app-test.menger.sh/ws _login menger --key builder --as builder
synapse --url wss://app-test.menger.sh/ws --as builder menger ui versions
```

This machine's agents are Ed25519 keys kept by synapse
(`~/.plexus/keys/<name>.key`, 0600):

| key | principal | holds |
|---|---|---|
| `builder` | `key:54a9677a…3b0d28` | `editor` on `*` — the machine's default agent |
| `pipeline` | `key:0ca8b6d1…227f60` | `viewer` on `*` + `deployer` — the pipeline's records, and `ui.push`: a release's on test, `ui prod`'s on prod |
| `operator` | `key:ba720a3d…3974b8e` | `--admin` — grants and break-glass, by hand only |

**Exit 77 means sign in**, not a dead server: `_login` once per machine
(and per server start for a throwaway); synapse re-mints the session from
the key after a restart or expiry. Run `_login` for another key with `--as`
and then `_login` builder again last (SYNAPSE-16). Never put a token or a
seed in argv or the environment.

### Reading and writing tickets

```sh
synapse -P 4460 menger tickets health
synapse -P 4460 menger tickets get --id MENGER/ORG-3
synapse -P 4460 menger tickets list --epic MNG --summary true
synapse -P 4460 menger tickets list --filter 'blocked' --at 1000 --summary true --limit 20
synapse -P 4460 menger tickets list --epic MENGER --summary true --limit 1000 --after MENGER-1000
synapse -P 4460 menger tickets list --summary true --limit 200 --fields id,title,kind,status
synapse -P 4460 menger tickets find --query watch --filter 'not category done'
synapse -P 4460 menger tickets search --query 'plcement wave'
synapse -P 4460 menger tickets search --query 'set_status' --filter 'not category done' --limit 5 --offset 0
synapse -P 4460 menger tickets history --id MNG-7
synapse -P 4460 menger tickets watch          # open-ended
synapse -P 4460 menger tickets watch --filter 'category in (active, review)' --membership true
synapse -P 4460 menger tickets watch --actor key:54a9677a62e4289ee5a2d0a4751a6f188abafd8b1f2b2d4019ec0768eb3b0d28   # open-ended: only the writes of that principal, each wrote (TICKETS-39)
```

A body is a file (`--body @body.md`, its contents exactly), never
`"$(cat …)"`:

```sh
synapse -P 4460 menger tickets create --epic KILN --kind scope --title "the kiln" --body @body.md
synapse -P 4460 menger tickets create --epic KILN --title "a firing log" --kind build --parent KILN-1 --blocked-by KILN-5 --severity High
synapse -P 4460 menger tickets amend --id KILN-3 --body @body.md
synapse -P 4460 menger tickets set_status --id MNG-1 --status Ready
synapse -P 4460 menger tickets set_status --id MNG-7 --status Canceled --message "folded into MNG-9"
synapse -P 4460 menger tickets set_status --id MNG-7 --status Pending --restore-children true
synapse -P 4460 menger tickets set_kind --id IDENTITY-1 --kind scope
synapse -P 4460 menger tickets set_kind --id MNG-40 --kind gap --status Ready
synapse -P 4460 menger tickets set_parent --id KILN-9 --parent KILN-2
synapse -P 4460 menger tickets label --id MENGER-40 --add needs-you
synapse -P 4460 menger tickets commits link --id MNG-10 --commits 77df9a0 --commits volt@1a2b3c4
synapse -P 4460 menger tickets commits unlink --id MNG-10 --commits 77df9a0
```

**`update`** (MENGER-30) changes any part of a ticket in one write — all of
it or none, each aspect by its own write's rules, a refusal naming every
reason; it answers `updated { ticket, changed }`. It is how a blocker is
added after filing, or a severity changed (`none` clears it).
**`update_many`** (ACT-2) is the same to many — `--ids`, or `--filter` (at
most `--max`, default 500) — plus `--label` / `--unlabel`:

```sh
synapse -P 4460 menger tickets update --id THEME-4 --block THEME-7
synapse -P 4460 menger tickets update --id MENGER-30 --unblock MENGER-23 --block MENGER-29
synapse -P 4460 menger tickets update --id MENGER-40 --kind gap --status Ready --severity High --hidden false
synapse -P 4460 menger tickets update_many --ids THEME-9,THEME-10 --status Ready --message "promoted"
synapse -P 4460 menger tickets update_many --filter 'label stale and not category done' --status Canceled
synapse -P 4460 menger tickets label --ids A-1,A-2 --add needs-you
```

**`delete`** (ACT-5, admin) removes tickets for good — refused while
children or a waiting ticket point at one unless told what moves
(`--children reparent|delete`, `--unblock true`); a tombstone stays, the
body is kept 30 days for `undelete`, a number is never reused. Prefer
`Canceled` or `Superseded` for work that is not done. **`reshortcode`**
(ACT-6) moves tickets into another shortcode, renumbered, the old id pinned;
**`rename`** (TICKETS-26) moves one into a subtask id under its own parent.
**Subtasks** (TICKETS-28) are `<parent>.N`, hidden from the nav's views.
**`freeze`** / **`unfreeze`** (TICKETS-6, admin) stop and restart a scope's
growth:

```sh
synapse -P 4460 menger tickets delete --ids MENGER-40 --message "filed twice"
synapse -P 4460 menger tickets delete --ids THEME-12 --children reparent --unblock true
synapse -P 4460 menger tickets undelete --ids MENGER-40
synapse -P 4460 menger tickets reshortcode --ids THEME-9,THEME-10 --to LOOK
synapse -P 4460 menger tickets reshortcode --ids MENGER-2 --to APP --with-children true --dry-run true
synapse -P 4460 menger tickets reshortcode --ids KILN-4 --to KILN --new-scope "glazes" --parent KILN-1 --message "split out"
synapse -P 4460 menger tickets rename --id KILN-5 --to KILN-2.1 --dry-run true
synapse -P 4460 menger tickets subtasks create --parent KILN-2 --title "load the shelves"
synapse -P 4460 menger tickets subtasks list --parent KILN-2
synapse -P 4460 menger tickets freeze --id KILN-1
synapse -P 4460 menger tickets unfreeze --id KILN-1
```

**The archive** (ARCHIVE-2) is a mark apart from status — a ticket with its
whole subtree out of every view unless a filter names `archived`; `restore`
brings it back with its archived ancestors. An archive may be tagged
(ARCHIVE-6: `--tags`, each a label; none is as before), and `archived tag
<name>` finds what carries one:

```sh
synapse -P 4460 menger tickets archive --ids KILN-1 --dry-run true --message "first season fired"
synapse -P 4460 menger tickets archive --ids KILN-1 --tags season-1,kiln --message "first season fired"
synapse -P 4460 menger tickets list --filter 'archived tag season-1' --summary true
synapse -P 4460 menger tickets archive --filter 'category done and under KILN' --max 500
synapse -P 4460 menger tickets restore --ids KILN-4 --with-children true
```

**Revisions** (TICKETS-7) — every write of a ticket's own fields keeps one;
a restore is an `update`:

```sh
synapse -P 4460 menger tickets revisions list --id DEPLOY-9 --limit 20
synapse -P 4460 menger tickets revisions get --id DEPLOY-9 --rev 3
synapse -P 4460 menger tickets revisions diff --id DEPLOY-9 --from 3 --to 5 --text true
synapse -P 4460 menger tickets revisions restore --id DEPLOY-9 --rev 3 --fields body --message "why"
```

### Questions and the queue

A question is an input of a ticket's body; `ask` appends a text one. An
agent queues the ticket, then waits (`await_reply`, open-ended) for the
first response. `queued` and `inputs list` are pages (`--limit`, `--after`
the `next` a page answered):

```sh
synapse -P 4460 menger tickets inputs list --state open --limit 50
synapse -P 4460 menger tickets inputs ask --ticket KILN-2 --question "Hold at cone 6 or 5?"
synapse -P 4460 menger tickets inputs answer --ticket KILN-2 --input ask-1 --value.type text --value.text "cone 6"
synapse -P 4460 menger tickets inputs close --ticket KILN-2 --input ask-1
synapse -P 4460 menger tickets inputs reopen --ticket KILN-2 --input ask-1
synapse -P 4460 menger tickets inputs clear --ticket KILN-2 --input ask-1
synapse -P 4460 menger tickets queue --id KILN-2 --urgency blocking --reason "idle until it is decided" --input ask-1
synapse -P 4460 menger tickets queued --limit 50
synapse -P 4460 menger tickets snooze --id KILN-2 --minutes 60
synapse -P 4460 menger tickets request_changes --id KILN-2 --body @body.md
synapse -P 4460 menger tickets unqueue --id KILN-2
synapse -P 4460 menger tickets await_reply --id KILN-2 --input ask-1 --timeout-minutes 30    # open-ended
synapse -P 4460 menger tickets list --filter 'queued now or asking or asked' --summary true
```

### Filters, the nav and the order of work

A filter is one quoted flag in FILTER-3's language, answered from the
cells: `ready and kind build and in SCALE`, `status in (Pending, Ready)`,
`not category static`, `under X` (X and its descendants, or a shortcode
and those hosted under it), groups nested to any depth, `saved "Name"`.
History reads the log (MENGER-13): `entered <status> [window] [by who]`,
`moved …`, `changed …`, `created …`, `archived …`; a time modifies the rule
before it. README "Filters" has the words, and the words of the services
v2 cut, which are refused by name:

```sh
synapse -P 4460 menger tickets list --filter 'status "In Review" within 12h' --summary true
synapse -P 4460 menger tickets list --filter 'kind gap within 7d or created after 2026-10-01' --summary true
synapse -P 4460 menger tickets list --filter 'entered Complete this week by owner' --tz Europe/Berlin --summary true
synapse -P 4460 menger tickets list --filter 'archived within 7d' --summary true
synapse -P 4460 menger tickets list --filter 'saved "Needs you" or label needs-you' --summary true
synapse -P 4460 menger tickets filters save --name "Open builds" --filter 'kind build and not category done'
synapse -P 4460 menger tickets filters list
synapse -P 4460 menger tickets filters get --name "Open builds"
synapse -P 4460 menger tickets filters check --filter 'saved "Open builds" and ready'
synapse -P 4460 menger tickets filters rename --name "Open builds" --to "Builds"
synapse -P 4460 menger tickets filters delete --name "Builds"
synapse -P 4460 menger tickets nav groups
synapse -P 4460 menger tickets nav extents
synapse -P 4460 menger tickets nav counts --filter 'ready and kind build'
synapse -P 4460 menger tickets nav facets --filter 'status Ready and kind build' --base 'not category done'
synapse -P 4460 menger tickets nav member --ids FILTER-4,FILTER-5 --filter 'status Ready'
synapse -P 4460 menger tickets nav tree --epic FILTER --filter 'status Ready'
synapse -P 4460 menger tickets nav tree --parent FILTER-1 --filter 'not category done' --matches-only true --keep FILTER-23 --limit 50
synapse -P 4460 menger tickets work ready --filter 'kind build and in SCALE' --summary true
synapse -P 4460 menger tickets work waves --epics MENGER,TICKETS --kinds build,gap
synapse -P 4460 menger tickets work waves_under --id MENGER-1
synapse -P 4460 menger tickets work waves_to --id MENGER-30
synapse -P 4460 menger tickets work blockers --id MENGER-30
```

### Addresses, organizations, members

A shortcode is unique within its namespace (ORG-3); every `--id`,
`--parent`, `--blocked-by`, `--epic` and `under` takes any short form of a
ticket's address (`MENGER/ORG-3`, `ACCESS/ORG-3`, the bare id); a name that
fits two is refused in band, naming each candidate. **Every ticket has a
uid** (TICKETS-35, on v2 V2-42: 8 characters of Crockford's base32,
`7k3mq2xa`, kept through every move): each of those takes it too, bare or in
the UI's link, `#/t/<uid>/<ID>-<slug>` — which the UI makes from one helper,
`ui/src/ticket-links.svelte`, real Svelte (svelte/1) (README "A ticket's uid", "A ticket's link"). A scope roots its own
shortcode (ORG-5). Every ticket is in one organization (ORG-4) and one epic
(ORG-13; V2-25: the `epics` methods went — a read is the organization's
whole set, and an epic is named only in an address). A grant's scope is `*`, `org:`, a shortcode, a ticket
alone or `under` a ticket (ACCESS-21); a team holds grants for its members
(ACCESS-22); `--everyone true` grants every signed-in principal
(ACCESS-57). A principal asks an organization it holds a role in for a
role (ACCESS-66, `members access`: never admin; one open request a role,
16 at most): `request`, `mine` and `withdraw --id` are any signed-in
caller's; `list`, `approve --id [--scope] [--replace true]` and `decline
--id [--note]` an admin's of that organization or of `*` — an approval that
would replace another role held there answers `held` instead, and an
admin's rows name people by the directory's member id, never a principal.
An agent with a key of its own asks to be connected
(ACCESS-80): `members pair` answers its pairing code, and its person types
the code on `#/permissions` (Connect an agent: `members pairing`, an admin's
of anything) and grants it a role there. README "Addresses", "Organizations", "Members and roles":

```sh
synapse -P 4460 menger tickets create --epic PLEXUS/THEME --title "a build in PLEXUS's THEME"
synapse -P 4460 menger orgs list
synapse -P 4460 menger orgs create --name acme --admin key:54a9677a62e4289ee5a2d0a4751a6f188abafd8b1f2b2d4019ec0768eb3b0d28
synapse -P 4460 menger orgs rename --name acme --to acme-co
synapse -P 4460 menger orgs delete --name acme-co
synapse -P 4460 menger tickets reshortcode --ids MENGER-40 --to hypermemetic:fresh:MENGER --dry-run true
synapse -P 4460 menger members mine
synapse -P 4460 menger members list
synapse -P 4460 menger members grant --principal key:54a9677a62e4289ee5a2d0a4751a6f188abafd8b1f2b2d4019ec0768eb3b0d28 --scope 'under MENGER-5' --role viewer
synapse -P 4460 menger members revoke --principal key:54a9677a62e4289ee5a2d0a4751a6f188abafd8b1f2b2d4019ec0768eb3b0d28 --scope 'under MENGER-5'
synapse -P 4460 menger members grant --everyone true --scope DOCS --role viewer
synapse -P 4460 menger members revoke --everyone true --scope DOCS
synapse -P 4460 menger members requests
synapse -P 4460 menger members pair --note 'kiln-bot on the laptop'
synapse -P 4460 menger members pairing --code ABCD-EFGH
synapse -P 4460 menger members teams create --name release-crew
synapse -P 4460 menger members teams list
synapse -P 4460 menger members teams add --team release-crew --principal key:54a9677a62e4289ee5a2d0a4751a6f188abafd8b1f2b2d4019ec0768eb3b0d28
synapse -P 4460 menger members grant --team release-crew --scope 'under MENGER-5' --role editor
synapse -P 4460 menger members teams show --team release-crew
synapse -P 4460 menger members teams remove --team release-crew --principal key:54a9677a62e4289ee5a2d0a4751a6f188abafd8b1f2b2d4019ec0768eb3b0d28
synapse -P 4460 menger members teams rename --team release-crew --to ship-crew
synapse -P 4460 menger members teams delete --team ship-crew
synapse -P 4460 menger members access request --org hypermemetic --role viewer --note 'to read the docs'
synapse -P 4460 menger members access mine
synapse -P 4460 menger members access list --state open
synapse -P 4460 menger members access decline --id 1 --note 'not this quarter'
synapse -P 4460 menger members access approve --id 1 --scope hypermemetic:DOCS
synapse -P 4460 menger members access withdraw --id 1
```

### Login and the AUTH protocol

In the build with login (`--features login`, DIST-26) login is always on
(ACCESS-24): `--auth-provider` names at least one provider — `key`
(agents), `idp=…`, `auth0=…`, `oidc:<name>=…`, `workos=…` or `nostr=…` —
else menger runs as its local admin on loopback, or refuses beyond it. The
default build has no login: on loopback alone, a caller with no credential
is the local admin (the `key` provider still checks a proof or a session
presented), and every provider flag is refused at start. Sessions are kept beside the database
(`<database>.sessions.jsonl`, FRAME-21), so a restart or a deploy signs no
browser and no agent out. Each becomes an adapter at the WebSocket upgrade; nothing past
the upgrade knows the provider. An anonymous connection reaches `auth`'s
door and nothing else. **Every method is its own grant** (AUTH-7), a role is
a list of grants declared with `roles(...)` on each activation (`admin`
holds all), and plexus-core's gate decides every call — a write by its
target, a read wherever its grant is held, answering only from there. A
refusal is typed (`error_kind: forbidden`, `grant`, `scope`, `roles`,
`held_on`). A new method gets a role by being listed in its activation's
`roles(...)`; unlisted, only admin holds it. An agent's session may be
minted with a ceiling (`role@SCOPE`). `auth role_set --role R --grants G,…`
(admin on `*`) changes a role; `auth grant` / `auth revoke` take
`--principal --role --scope`; `auth login --flow` and `auth signup [--via]`
are the door's; `session login [--ttl-secs] [--scope]` mints an agent's
session:

```sh
synapse -P 4460 menger session whoami
synapse -P 4460 menger session providers
synapse -P 4460 menger auth whoami
synapse -P 4460 menger auth providers
synapse -P 4460 menger auth roles
synapse -P 4460 menger auth requires --method tickets.set_status
synapse -P 4460 menger auth waiting
```

**Limits** (ACCESS-29): connections in all, per IP, per principal and
anonymous (429 past them), calls open on one connection (`error_kind:
too_many_calls`), an idle connection, an unused browser sign-in, titles
(1 KiB), filters (4 KiB), bodies (8 MiB), `list` pages (1,000 unless
`--limit`, at most 10,000 — page with `page.next`). README "Limits and
caps".

**Every parameter is a type** (ACCESS-8, `tickets-api/src/vocab/`): a value
its type refuses is `-32602 invalid_params` naming the parameter, before the
method runs, and so is a key no parameter claims — ``unknown field
`sumary`; tickets.list takes: …`` (MACRO-31; `unknown field` is what
synapse heals a stale schema cache on), so a typo in `-p` JSON is refused,
never read as the default; domain refusals stay in band. An enum flag
takes its canonical spelling only (`--status Coding`, `--kind` lower case). A new parameter gets
a type in the vocabulary — every activation is `typed_params` and
`tickets-api/tests/param_types.rs` holds the flag.

## Asking the owner

A question for the owner is filed on its ticket, never asked only in
conversation (owner, 2026-10-12, MENGER-12): label the ticket `needs-you`
with the reason in its body, and mention the ticket id. Its saved filter,
`Needs you`, is `queued or asking or asked or label needs-you`; whoever acts
on it takes the label off:

```sh
synapse -P 4460 menger tickets label --id MENGER-40 --add needs-you
synapse -P 4460 menger tickets list --filter 'label needs-you' --summary true
synapse -P 4460 menger tickets label --id MENGER-40 --remove needs-you
```

The tracker (prod, v1) has more ways to ask, and to ask urgently;
menger-skills `asking` says when and how. An agent never answers its own
question.

## Conventions

- Plexus crates come from the **0.11 line by published version**, the
  fixed one (PLEXUS-16; KEEL-48 moved v2 from 0.8, V2-58 from 0.7):
  plexus-rpc 0.11 with its floor named — `plexus-core` 0.11.3,
  `plexus-macros` 0.11.2, `plexus-client`
  0.11, `plexus-transport` 0.10.1, `plexus-auth-core` 0.3.4, the security
  releases of 2026-11-10 and 2026-11-11 — and
  `plexus-webapp` 0.4, `plexus-login` 0.5, plexus-ui's `plexus-ui-service`
  and `plexus-ui-compiler` 0.4.1 (at one version; FRAME-1's rule), each once
  in the graph at no less (`tests/apart.rs`, `the_plexus_line_is_the_fixed_one`),
  so a clone of menger alone builds. A method that acts on the whole
  service is `#[method(everywhere)]` — the gate decides it on `*`; never a
  hand-written `is_everywhere()` — and an "also held on `*`?" ask is the
  gate's `check_everywhere`, which means every *data* scope (never
  `holds_activation()`). plexus-core 0.11.3 (KEEL-59) ends a held-open
  call whose reach lost a scope; a watch that re-scopes itself as the
  grants move (`entered` / `left`) and ends itself when nothing is held
  says so with `call::follows_its_reach()` — `tickets-api`'s `Following::of`
  does, for `tickets.watch` and `await_reply`. A scope beginning `/` (an address: the platform's
  door on an activation, ONE-6) and the word `self` are the platform's:
  every scope menger reads (`members::scope_of`, ceilings) refuses them,
  named, and a ceiling entry on one holds no ticket. Every listener names its hosts: the socket's
  go into `LoginOptions::allowed_hosts`, the shell's into plexus-webapp's
  `HostList` (`serve_on_hosts`); nothing calls `allow_any_origin`,
  `allow_any_host` or `HostList::any`. Developing against a framework worktree is `PLEXUS_UI_SRC`
  for the tool and an uncommitted `[patch.crates-io]` for the crates, never a
  committed path. tether takes plexus-substrate and plexus-login
  from their public repositories, each at a revision (PLEXUS-13, V2-44), the
  plexus-login being the one substrate names — still the 0.7 line, since
  plexus-substrate has no later revision yet (V2-58; left as it is by KEEL-48). Every activation is `impl FooActivation` (MACRO-13,
  MACRO-21): the stem names the namespace, the trait and the client.
- **Workspace members** (`Cargo.toml`): `.`, `tickets-api`, `media`, `notes`, `quota`, `code`, `logs`;
  `tether/` is its own workspace. Three repositories
  hold what menger lifted out: `plexus-webapp` (FRAME-4; published),
  `plexus-login` (FRAME-4; published) and plexus-ui,
  of which menger takes `plexus-ui-service` (FRAME-5: a dependency, its
  routes mounted on the shell) and `plexus-ui-compiler` (FRAME-3: a
  dev-dependency) by published version. The engine, `plexus-ui-engine`, is in no graph of
  menger's: the framework's `plexus-ui` tool builds it (FRAME-8), and
  `scripts/plexus-ui` and `deploy/pipeline` build the tool from the
  version's tag (`scripts/plexus-ui-src`).
- The `tickets` activation lives ONCE, in `tickets-api/`
  (`menger-tickets-api`, MFE-11): the vocabulary, the store, and
  `activation/mod.rs`'s `#[activation]` on `impl TicketsActivation` (its
  server half behind the crate's default `server` feature). The macro emits
  `TicketsClient<T>` from it. Don't re-declare a wire type or a method
  signature anywhere else.
- **Every page goes out under a Content-Security-Policy** (ACCESS-28,
  `src/shell.rs`'s `PAGE_CSP`): no inline script but the page's own blocks,
  hashed; nothing from another origin; connections only to itself, its
  socket and loopback. Something a page needs from elsewhere is a change to
  that policy, made deliberately. A page in a body (a mockup, a raw-HTML
  body, EDITOR-14) runs in a sandboxed frame — plexus-ui's (COMPS-2: the
  engine's `bus.frame`, the ui routes' `/frame`, under `FRAME_CSP` alone) —
  never a `srcdoc`, which would inherit `PAGE_CSP`.
- Every RPC method returns `impl Stream<Item = …Event> + Send + 'static`;
  event enums use `#[serde(tag = "type", rename_all = "snake_case")]` with an
  in-band `Error { message }` variant.
- menger is DB-first: the database is the system of record. The repository
  holds the source and nothing of the store (owner, DEPLOY-5): no tickets,
  no snapshot of the live tracker as a fixture — test data is synthetic.
  The kinds are the owner's closed five (AGS-13) — `scope`, `execution`,
  `build`, `gap`, `spike` — and `doc` (SDLC-11), which is not work: born in
  `Doc`, never moved, never blocked or a blocker. File findings and
  references as docs, children of the ticket that produced them.
- A kind changes only through **`tickets.set_kind`** (SDLC-13), which moves
  everything kept by kind in one write; `--verify-derived` checks it.
- Architecture (owner-pinned): a service-wide in-memory cache
  (`tickets-api/src/store/`, re-exported as `menger::store`) is the ONLY
  interface the application has to tickets. Reads hit the cache, never
  storage, and are async-safe (no lock across an await, no I/O on the read
  path); writes go through the cache to the database. Don't hand any other
  module a database handle.
- **An activation keeps only its methods** (owner, 2026-10-12, MENGER-29).
  A method in an activation's `impl` is its attribute, the auth check and a
  match on what the store answers; its logic lives in the store (a write in
  a module of its own under `tickets-api/src/store/`, its tests in
  `store/tests_<topic>.rs`) or beside the activation
  (`activation/events.rs`, `activation/sight.rs`).
  `tickets-api/tests/sizes.rs` holds every activation file, and
  `store/mod.rs`, to a line budget; raise one only as a deliberate edit.
- **The frame** (ACCESS-13; README "The frame"): every activation is
  declared `auth = "required", request = MengerRequest, typed_params,
  roles(…)`; every method takes `#[from_auth(self.access.verify)] user:
  VerifiedUser` (never `auth: Option<&AuthContext>`, never `ctx.user_id`),
  its description and each parameter's are `///` docs, and its body is at
  most 15 lines — a permit or a scoped read, then `answered!` or a
  `*_stream` beside it. A call with no identity is the anonymous one
  (`menger::calls::caller`), which the gate holds to the anonymous view.
- **Capabilities** (ACCESS-9..12; README "Capabilities, reads, watches and
  writes"): `Access::verify` → `VerifiedUser`, then `permit` / `admin_of`;
  never build one by hand. Every public store read takes its reader and
  answers only its reach; every write takes the proof for what it writes,
  minted in `activation/writes.rs`; every watch holds its caller. Store tests
  read as `SYS` or `tests_reach::viewer_of` and write as `SYS.permit(id)`.
- A ticket's outputs are tickets (owner, 2026-09-06): a report, a spike's
  result or a finding is filed as a CHILD ticket of the ticket that made it,
  not as a file in the repository.
- Put diagrams in the relevant Menger ticket and link to that ticket in chat.
- **Tickets follow OpenSpec. That is the whole ticketing policy** (owner,
  2026-11-12: "We ticket following openspec now. that is our full ticketting
  policy"). A ticket body is plain markdown in OpenSpec's shape: Why, What
  Changes, Impact; each requirement a SHALL with WHEN / THEN scenarios;
  Design where it is needed; Tasks. The `ticketing` skill is removed; no
  other skill's advice on how a ticket is written applies.
- **A ticket exists only tied to a line of a spec** (owner, 2026-11-12: "We
  MUST link subtickets including scopes but all kinds, to be tied to a higher
  level spec"; and: "we MUST link tickets to particular lines inside of specs
  for them to exist. right now menger doesn't enforce this, but we will add
  it"). A ticket of any kind, a scope included, names the requirement it
  builds: it opens with `**Fulfils:** <PARENT> › <capability> ›
  *<requirement>*`, and that requirement in the parent says `**Built by:**
  <ticket>`. A part of a scope that is built is a direct subscope of it. A
  ticket that fits no requirement is not filed: the parent's spec is amended
  first, so the line is there to tie it to. menger does not refuse an untied
  ticket yet (the spec component marks one "tied to no requirement"); until
  it does, the rule is kept by hand, and a ticket found untied is tied or
  closed.
- Planning is in the tracker, per menger-skills (`../menger-skills`:
  `planning`, `asking`, `building`, `reaching`; `ought` is
  retired). Tickets are born `Draft` (TICKETS-13) and stay `Draft` or
  `Pending` until the owner promotes them to `Ready`; implementation does
  not begin on a `Draft` or `Pending` ticket. The lifecycle is `Draft →
  Pending → Ready → Coding → In Review → Complete` (+ `Superseded` /
  `Canceled`): set **`Coding`** the moment work starts and record the branch
  on the ticket; set **`In Review`** in the step that finishes it — gate
  green, committed, **the commit linked** (SDLC-9: `tickets commits link
  --id X --commits <hash>`, `repo@hash` outside menger); the deploy to test
  sets `Complete`.
  **In Review carries the work itself** (owner, 2026-12-10: "we need to
  output tangibles into the review itself. if it's a frontend that's
  screenshots or videos of the work. if it's backend then code snippets
  suffice"): the step that sets it shows what was built, on the ticket —
  screenshots or a video for a frontend, code snippets for a backend.
  menger-skills `building` says the same.
- **A scope roots its own shortcode** (ORG-5): a new area under a ticket is
  `create --kind scope --epic NEW --parent X`. **Three roots** (owner,
  2026-10-08): MENGER, PLEXUS and OUGHT; a new shortcode never adds a root.
  menger's areas are hosted under MENGER-1 (APP, STORE, TICKETS, RUN, and V2
  with UI under it); work on the platform goes under PLEXUS-1.
- Wire protocol notes are in README "Surface" — `tests/wire.rs` is the
  executable reference, `tests/v2_surface.rs` holds what v2 serves.
- Delegation (owner, 2026-09-06): implementation subagents run on Opus
  (`model: opus`); worktree isolation; one commit per ticket. A worktree
  builds into a target of its own (`CARGO_TARGET_DIR=~/.cache/cargo-target/<TICKET>`)
  and is removed in the same pass as its merge (MENGER-41). **An agent
  cleans up with `scripts/cleanup-gate.sh`, never a hand-written `rm -r`**
  (RUN-21): `scripts/cleanup-gate.sh NAME` says what the gate NAME left —
  its worktree and branch, its cargo build-dirs, `~/.cache/cargo-target/NAME`,
  `/tmp/menger-NAME.db*`, its session scratch — and `--yes` removes it and
  logs it; `--path P` takes one path by its shape, `--list` surveys every
  leftover and removes nothing. It refuses `/`, `$HOME`, a main checkout, a
  shared target, `~/.local/share/menger`, a dirty worktree and anything in
  use — a refusal is the answer, not a cue for `rm`. Its tests:
  `scripts/tests/cleanup-gate`. **Never `git stash` in a worktree**: a
  stash is the repository's, shared by every worktree, and another agent's
  `stash pop` takes yours (PERF-22, 2026-10-30); a work in progress is a
  commit on your branch.
- **Tests per ticket are a selection; the suite runs per batch** (CI-3,
  owner 2026-10-18). A ticket's gate is the tests it adds and the nearest
  ones it touches (`cargo test -p <crate> <filter>`, the one wire test, the
  one browser test; and `cargo test --workspace --doc` when a public signature or a crate's doc
  example moves — a lone `-p <crate> --doc` is a false red, the examples resolve only under the
  workspace's feature unification; PERF-20) — never `cargo test --workspace` per ticket. Merges
  gather on the branch, and the full suite runs once against the batch,
  right after its deploy to test (`deploy/pipeline suite`); a red one keeps
  the release from prod. A red there is the batch's: find the commit, file a
  gap that blocks its ticket, fix or revert, build again.
- **Builds clean up after themselves** (CI-2): the `systemd --user` timer
  `menger-sweep.timer` (hourly; `scripts/sweep/install.sh --start`) runs
  `cleanup-gate.sh --sweep --yes`, then `scripts/disk-check.sh --alert`.
  It also takes the throwaway's `ui8-*` work directories (RUN-34) in a
  scratch root — `~/.cache/menger-perf-scratch`, or one `MENGER_SCRATCH_DIRS`
  names in `~/.config/menger/sweep.env` — once idle an hour, at the next
  hourly sweep (below `/tmp/claude-UID/` the caller removes them by `--path`).
  And a stopped dev server's files in `/tmp` (SCRATCH-NAMES; owner: "it
  should remove everything") — `menger-NAME.db` and every sibling named
  after it, `-shm`, `-wal`, `.sessions.jsonl(.lock)`, `.log`,
  `.media.blobs/` — as one set: taken once every file of it is idle an hour
  and nothing holds any of it open, else all of it kept and said.
  `deploy/pipeline build` refuses up front under 50 GB free or at 90% used.
  Before a long gate of your own, `scripts/disk-check.sh` (exit 3: low).

## Naming: a Plexus backend is a *service*, never a *hub*

**Owner, 2026-10-29: "we don't call them hubs anymore. we call them services."** Every
name says service: `DynamicService`, `PlexusService`, `ServiceTransport`,
`service-codegen`, "the Rust service", "service to service", `--service`.
Any remnant of *hub* found anywhere — an identifier, a flag, a crate or
binary name, a doc, a skill, a ticket body, a commit message — is renamed to
*service* the moment it is seen (the sweep is tracked under PLEXUS-1; a
builder renames what is inside its own scope and never writes a new *hub*).
The only *hub* that stays is a foreign name we do not own (GitHub, a
third-party crate's API).
