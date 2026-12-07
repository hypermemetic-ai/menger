<!-- fault-watch: what goes wrong on a page, named by one closed list of kinds, shown to the reader, kept in this
     browser until the server has it, and sent to the log `ui_failures`. The server writes who sent it and when; this
     file sends no name. No note text, call parameter, token or address beyond the page's own route is kept. -->
<script module>
  export const uses = ["logs.append"];
  /** Every kind a failure may be, the fields it carries, and what its reader is told. */
  export const KINDS = {
    component_missing: { fields: ["component", "version"], say: () => "Part of this page could not load." },
    component_failed: { fields: ["component", "version", "reason"], say: () => "Part of this page stopped working." },
    media_missing: { fields: ["media"], say: () => "A picture or file could not load." },
    file_missing: { fields: ["path", "status"], say: () => "Part of this page could not load." },
    browser_refused: { fields: ["action"], say: (f) => `Your browser would not allow ${f.action}.` },
    unexpected: { fields: ["reason", "at"], say: () => "Something on this page went wrong." },
  };
  /** The more serious is shown over the less; a page's missing pictures are one failure, counted. */
  const RANK = { media_missing: 0, browser_refused: 1, unexpected: 1, file_missing: 2, component_failed: 3, component_missing: 3 };
  const KEY = "menger.failures", MAX = 50;
  const cut = (s, n = 200) => String(s ?? "").replace(/\b(mgs_|key:)\S+/g, "[removed]").slice(0, n);
  /** A failure of a known kind with its own fields, or a throw: a mistake in the code that reports. */
  export function failure(kind, fields = {}) {
    const k = KINDS[kind];
    if (!k) throw new Error("unknown failure kind " + kind);
    return { kind, detail: Object.fromEntries(k.fields.map((f) => [f, cut(fields[f])])) };
  }
  const read = () => { try { return JSON.parse(localStorage.getItem(KEY)) ?? []; } catch { return []; } };
  const write = (q) => { try { localStorage.setItem(KEY, JSON.stringify(q.slice(-MAX))); } catch { /* this page only */ } };
  const random = () => Array.from(crypto.getRandomValues(new Uint8Array(6)), (n) => n.toString(16).padStart(2, "0")).join("");
  function session() {
    try { const s = sessionStorage.getItem("menger.session") ?? random(); sessionStorage.setItem("menger.session", s); return s; } catch { return "none"; }
  }
</script>

<script>
  import { bus } from "plexus-ui/host";
  const b = bus();
  // SURFACE-10: `sheet`, drawn on the sheet — a failure as it is shown, kept nowhere and sent nowhere; nothing is watched there.
  let { sheet = null } = $props();
  let shown = $state(sheet ? { id: "sheet00000000", kind: "unexpected", text: KINDS.unexpected.say({}), detail: { reason: "the sheet's sample", at: "sheet" } } : null), sent = $state(false), timer = null, sending = false, wait = 1000;

  function report(f) {
    const q = read(), session_id = session(), route = (location.hash || "#/").split("?")[0].replace(/^(#\/(search|f))\/.*/, "$1").slice(0, 120);
    const print = JSON.stringify([f.kind, f.kind === "media_missing" ? null : f.detail, route, session_id]);
    const same = q.find((e) => e.print === print);
    if (same) same.entry.times++;
    else q.push({ print, entry: { id: random(), kind: f.kind, detail: f.detail, route, session: session_id, times: 1, first_at: Date.now(), ui: document.querySelector('meta[name="menger-ui-version"]')?.content.slice(0, 12) ?? "" } });
    write(q);
    const e = (same ?? q[q.length - 1]).entry;
    if (!same && (!shown || RANK[f.kind] > RANK[shown.kind])) { shown = { id: e.id, kind: f.kind, text: KINDS[f.kind].say(f.detail), detail: e.detail }; sent = false; }
    soon(400);
  }
  function soon(ms) { clearTimeout(timer); timer = setTimeout(flush, ms); }
  async function flush() {
    const q = read();
    if (!q.length || sending) return;
    sending = true;
    let ok = false;
    try { ok = (await b.call("logs.append", { log: "ui_failures", entries: JSON.stringify(q.map((e) => e.entry)) })).ok; } catch { /* kept, tried again */ }
    sending = false;
    if (!ok) { wait = Math.min(wait * 2, 60000); return soon(wait); }
    wait = 1000;
    const gone = new Set(q.map((e) => e.entry.id));
    write(read().filter((e) => !gone.has(e.entry.id)));
    if (shown && gone.has(shown.id)) sent = true;
  }
  // Code on the page reports with the closed list; a mistake in the report is itself reported.
  if (!sheet) b.on("failure", (d) => { try { report(failure(d?.kind, d)); } catch (e) { report(failure("unexpected", { reason: e.message, at: "failure" })); } });

  $effect(() => {
    if (sheet) return;
    const thrown = (e) => {
      const t = e.target;
      if (t instanceof HTMLImageElement || t instanceof HTMLVideoElement || t instanceof HTMLAudioElement) {
        const m = (t.currentSrc || t.src || "").match(/\/media\/([0-9a-f]{12})/);
        return m ? report(failure("media_missing", { media: m[1] })) : undefined;
      }
      // A browser says this when a size changed again while being measured: nothing failed.
      if (/^ResizeObserver loop/.test(e.message ?? "")) return;
      if (e.message) report(failure("unexpected", { reason: e.message, at: (e.filename ?? "").split("/").pop() + ":" + e.lineno }));
    };
    const rejected = (e) => { if (e.reason?.name !== "AbortError") report(failure("unexpected", { reason: e.reason?.message ?? e.reason, at: "promise" })); };
    const real = window.fetch;
    const watched = async (...a) => {
      const r = await real(...a);
      const m = new URL(r.url || location.href).pathname.match(/^\/app\/([0-9a-f]{12})[0-9a-f]*\/(.+)$/);
      // A bundle of components alone has no engine and no list of its own: those two are answered by this page's.
      if (m && r.status >= 400 && !/^(components\.json|engine\.wasm)$/.test(m[2]))
        report(m[2] === "manifest.json" ? failure("component_missing", { component: "", version: m[1] }) : failure("file_missing", { path: m[2], status: r.status }));
      return r;
    };
    window.fetch = watched;
    const marks = new MutationObserver((ms) => { for (const x of ms) if (x.target.hasAttribute("data-failed")) report(failure("component_failed", { component: x.target.dataset.fillComponent ?? x.target.localName, version: (x.target.dataset.fillVersion ?? "").slice(0, 12), reason: x.target.dataset.failed })); });
    marks.observe(document.documentElement, { subtree: true, attributes: true, attributeFilter: ["data-failed"] });
    addEventListener("error", thrown, true);
    addEventListener("unhandledrejection", rejected);
    addEventListener("online", flush);
    flush();
    return () => {
      if (window.fetch === watched) window.fetch = real;
      marks.disconnect(); clearTimeout(timer);
      removeEventListener("error", thrown, true); removeEventListener("unhandledrejection", rejected); removeEventListener("online", flush);
    };
  });
</script>

{#if shown}
  <div class="fault" role="alert" data-failure={shown.kind} title="Click to copy"
       data-copy={[shown.text, "kind: " + shown.kind, ...Object.entries(shown.detail ?? {}).filter(([, v]) => v).map(([k, v]) => k + ": " + v), "report: " + shown.id, "session: " + session()].join("\n")}>
    <span><b>{shown.text}</b> {sent ? "Report sent" : "Report saved here"}: {shown.id}</span>
    <button type="button" onclick={() => location.reload()}>Try again</button>
    <button type="button" onclick={() => (shown = null)}>Dismiss</button>
  </div>
{/if}

<style>
  @keyframes fault-in { from { opacity: 0; transform: translateY(12px); } }
  @media (prefers-reduced-motion: no-preference) { .fault { animation: fault-in var(--m-panel) cubic-bezier(.16,1,.3,1); } }
  .fault { position: fixed; z-index: 60; left: calc(var(--side, 0px) + 16px); bottom: calc(var(--foot, 0px) + 16px); max-width: min(560px, calc(100vw - var(--side, 0px) - 32px)); display: flex; flex-wrap: wrap; gap: 8px 14px; align-items: center; padding: 12px 14px; white-space: normal; font: 15px/1.4 var(--font-text); color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-left: 4px solid var(--warn); box-shadow: 0 10px 30px var(--shadow); }
  .fault span { flex: 1 1 260px; }
  .fault button { min-height: 44px; padding: 0 14px; }
</style>
