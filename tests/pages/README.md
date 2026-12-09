# tests/pages — a feature group's browser cases (SURFACE-1)

One file a ticket, `<group>.mjs`, `export default async (ctx) => { … }`, run
by `node tests/pages_browser.mjs --group <group>` alone or with every other
file after the board's cases (`--group all`, or no flag). `ctx` is the
runner's helpers: `test(name, body)`, `assert`, `eventually(what, fn, ms)`,
`sleep`, `typeBursts`, `openPage(route, { signedIn })` → `{ context, page,
seen }`, `marked`/`sameDocument` (no reload), `sy(activation, method,
...flags)` (synapse against the throwaway as the owner), `summaries`,
`extentsNow`, `groupsNow`, `section`/`main`/`nav`/`palette(page, B, …)`,
`rowIds`, `attrs`, `boardUp`, `BOARDS`, `server` (`origin`, `ws`), `token`,
`session`, `v1`/`v2` (the bundles pushed), `pages`, `fs`, `path`. A case
names its marks (`data-surface`, `[data-id]`, `[data-field]`,
`[data-action]`, `[data-form]`, `[data-refused]`).

Engines. A case runs in the runner's Chromium; one that measures every
engine (`ticket-page.mjs`'s `every_element_of_the_ticket_page_fits_the_window`)
launches Firefox itself and asks `scripts/ui-throwaway.mjs`'s `webkit()` for
WebKit. Playwright's own WebKit needs Ubuntu's libraries and does not start
on Fedora, so WebKit is opt-in: `MENGER_WEBKIT=container` runs it in
Playwright's image (`mcr.microsoft.com/playwright:v<perf/'s version>-noble`,
Docker, `--network host`), `MENGER_WEBKIT_WS=ws://…` connects to a Playwright
server already running. Without either the case says `webkit: NOT MEASURED`
and why; with either, a WebKit that does not start fails it. The fit case
also reads `FITS_ENGINES` (`chromium,firefox,webkit`), `FITS_VIEWPORTS`
(`390x844,1440x900`) to narrow it, `FITS_SHOTS=DIR` for a full-page shot of
every state and `FITS_TABLE=FILE` for what it measured, as JSON.
