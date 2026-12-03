<!-- NOTES-21: a kept .tar, .tar.gz or .tgz as a tree of its files, read in the browser (owner, 2026-12-03: "also
     add a tar explorer"). The archive is streamed from its own address, its headers read and its files passed
     over, so one larger than memory is listed too; a file inside is read by streaming again to where it is.
     A text is shown as text, an image as an image, any file is downloaded; nothing inside ever runs. At most
     ENTRIES files are listed and READ_MAX bytes unpacked: past either it says so. `explorer(href)` is plain DOM,
     so media-draw draws it in a note and a ticket, and page-media on its page. Marks: `[data-tar]`
     (`data-state=idle|reading|read|refused`), `[data-tar-file=<path>]`, `[data-tar-show]`, `[data-action=tar-open|tar-download]`. -->
<script module>
  export const uses = [];
  export const ENTRIES = 20000;
  export const READ_MAX = 2 * 1024 ** 3;
  export const TEXT_MAX = 512 * 1024;
  export const SAVE_MAX = 256 * 1024 ** 2;
  const IMAGES = { png: "image/png", jpg: "image/jpeg", jpeg: "image/jpeg", gif: "image/gif", webp: "image/webp" };

  /** Whether a file's name says it is an archive this reads. */
  export const isTar = (name) => /\.(tar|tar\.gz|tgz)$/i.test(name ?? "");

  /** Bytes taken in order from a stream, the ones passed over never kept. */
  function reader(stream) {
    const r = stream.getReader();
    let buf = new Uint8Array(0), at = 0;
    const more = async () => {
      const { done, value } = await r.read();
      if (done) return false;
      if (at + value.length > READ_MAX) throw new Error("the archive is too large to look inside here: download it");
      buf = value;
      return true;
    };
    return {
      get at() { return at; },
      async take(n) {
        const out = new Uint8Array(n);
        let have = 0;
        while (have < n) {
          if (!buf.length && !(await more())) { if (have === 0) return null; throw new Error("the archive ends in the middle of a file"); }
          const part = buf.subarray(0, n - have);
          out.set(part, have);
          have += part.length; at += part.length;
          buf = buf.subarray(part.length);
        }
        return out;
      },
      async skip(n) {
        let left = n;
        while (left > 0) {
          if (!buf.length && !(await more())) throw new Error("the archive ends in the middle of a file");
          const k = Math.min(left, buf.length);
          buf = buf.subarray(k); left -= k; at += k;
        }
      },
      stop: () => r.cancel().catch(() => {}),
    };
  }

  const words = new TextDecoder();
  const cstr = (b) => { const z = b.indexOf(0); return words.decode(z < 0 ? b : b.subarray(0, z)); };
  function number(b) {
    if (b[0] & 0x80) { let n = b[0] & 0x7f; for (const x of b.subarray(1)) n = n * 256 + x; return n; }
    const s = cstr(b).trim();
    if (!/^[0-7]*$/.test(s)) throw new Error("this is not a tar file");
    return s ? parseInt(s, 8) : 0;
  }
  function pax(b) {
    const out = {};
    for (let i = 0; i < b.length;) {
      const sp = b.indexOf(32, i), n = Number(words.decode(b.subarray(i, sp)));
      if (sp < 0 || !Number.isInteger(n) || n < 5 || i + n > b.length) break;
      const rec = words.decode(b.subarray(sp + 1, i + n - 1)), eq = rec.indexOf("=");
      out[rec.slice(0, eq)] = rec.slice(eq + 1);
      i += n;
    }
    return out;
  }
  const small = (n) => { if (n > 1024 * 1024) throw new Error("this is not a tar file"); return n; };
  const pad = (n) => (512 - (n % 512)) % 512;

  /** Each entry as `{ path, size, dir, at }`, `at` where its bytes start; `visit` answers false to stop. */
  export async function walk(r, visit) {
    let long = null, ext = {};
    for (;;) {
      const h = await r.take(512);
      if (!h || h.every((x) => x === 0)) return;
      let sum = 0;
      for (let i = 0; i < 512; i++) sum += i >= 148 && i < 156 ? 32 : h[i];
      if (sum !== number(h.subarray(148, 156))) throw new Error("this is not a tar file, or it is damaged");
      const type = String.fromCharCode(h[156] || 48);
      let size = number(h.subarray(124, 136));
      if (type === "L" || type === "x" || type === "g" || type === "K") {
        const b = await r.take(small(size));
        await r.skip(pad(size));
        if (type === "L") long = cstr(b ?? new Uint8Array(0));
        if (type === "x") ext = pax(b ?? new Uint8Array(0));
        continue;
      }
      const prefix = cstr(h.subarray(257, 262)) === "ustar" ? cstr(h.subarray(345, 500)) : "";
      const raw = ext.path ?? long ?? (prefix ? prefix + "/" : "") + cstr(h.subarray(0, 100));
      if (ext.size != null) size = Number(ext.size);
      if (!Number.isSafeInteger(size) || size < 0) throw new Error("this is not a tar file");
      long = null; ext = {};
      const path = raw.split("/").filter((p) => p && p !== "." && p !== "..").join("/");
      const link = type === "1" || type === "2";
      const e = { path, size: link ? 0 : size, dir: type === "5", link, at: r.at };
      if (path && (e.dir || link || type === "0" || type === "7") && (await visit(e)) === false) return;
      await r.skip(size + pad(size) - (r.at - e.at));
    }
  }

  async function open(href) {
    const a = await fetch(href, { credentials: "same-origin" });
    if (!a.ok || !a.body) throw new Error(a.status === 404 ? "the file is not there, or not yours to read" : `the file could not be read (${a.status})`);
    // The first bytes say whether it is compressed; then they go back in front of the rest.
    const from = a.body.getReader();
    let first = await from.read();
    while (!first.done && first.value.length < 2) {
      const then = await from.read();
      if (then.done) break;
      const both = new Uint8Array(first.value.length + then.value.length);
      both.set(first.value); both.set(then.value, first.value.length);
      first = { done: false, value: both };
    }
    const whole = new ReadableStream({
      start(c) { if (first.value) c.enqueue(first.value); },
      async pull(c) { const { done, value } = await from.read(); if (done) c.close(); else c.enqueue(value); },
      cancel: (why) => from.cancel(why),
    });
    return reader(first.value?.[0] === 0x1f && first.value?.[1] === 0x8b ? whole.pipeThrough(new DecompressionStream("gzip")) : whole);
  }

  /** The archive at `href`, listed: `{ entries, cut }`. */
  export async function list(href) {
    const r = await open(href), entries = [];
    let cut = false;
    try {
      await walk(r, (e) => { if (entries.length >= ENTRIES) { cut = true; return false; } entries.push(e); });
    } finally { r.stop(); }
    return { entries, cut };
  }

  /** One file's bytes, at most `max` of them. */
  export async function read(href, entry, max) {
    const r = await open(href);
    try {
      await r.skip(entry.at);
      return (await r.take(Math.min(entry.size, max))) ?? new Uint8Array(0);
    } finally { r.stop(); }
  }

  const size = (n) => (n >= 1024 ** 2 ? `${(n / 1024 ** 2).toFixed(1)} MB` : n >= 1024 ? `${Math.round(n / 1024)} KB` : `${n} bytes`);
  function el(tag, attrs = {}, ...kids) {
    const e = document.createElement(tag);
    for (const [k, v] of Object.entries(attrs)) if (v != null) e.setAttribute(k, v);
    e.append(...kids);
    return e;
  }
  const CSS = `[data-tar]{display:block;width:100%;font:12px/1.5 var(--font-text);color:var(--ink);text-align:left}
[data-tar] button{font:inherit;color:var(--accent);background:none;border:0;padding:1px 4px;cursor:pointer;text-align:left}
[data-tar] button:focus-visible,[data-tar] summary:focus-visible{outline:2px solid var(--focus);outline-offset:1px}
[data-tar] .tree{max-height:320px;overflow:auto;border-top:var(--border) solid var(--line);margin-top:6px;padding-top:4px}
[data-tar] details>div{padding-left:14px}[data-tar] summary{cursor:pointer}
[data-tar] .row{display:flex;gap:8px;align-items:baseline}[data-tar] .row .name{flex:1;min-width:0;overflow-wrap:anywhere}
[data-tar] .n{color:var(--muted)}[data-tar] .no{color:var(--warn)}
[data-tar] pre{max-height:360px;overflow:auto;margin:6px 0 0;padding:8px;white-space:pre-wrap;overflow-wrap:anywhere;border:var(--border) solid var(--line);font-size:11px}
[data-tar] img{display:block;max-width:100%;max-height:360px;margin-top:6px}`;

  /** The explorer of the archive at `href`, as DOM. */
  export function explorer(href) {
    const box = el("div", { "data-tar": "", "data-state": "idle" }, el("style", {}, CSS));
    const start = el("button", { type: "button", "data-action": "tar-open" }, "look inside");
    const out = el("div");
    box.append(start, out);
    let url = null;
    const free = () => { if (url) URL.revokeObjectURL(url); url = null; };
    const refuse = (why) => { box.dataset.state = "refused"; out.replaceChildren(el("p", { class: "no", "data-refused": "" }, String(why?.message ?? why))); };

    async function save(e, b) {
      b.disabled = true;
      try {
        if (e.size > SAVE_MAX) throw new Error("too large to take out here: download the archive");
        const u = URL.createObjectURL(new Blob([await read(href, e, e.size)], { type: "application/octet-stream" }));
        el("a", { href: u, download: e.path.split("/").pop() }).click();
        setTimeout(() => URL.revokeObjectURL(u), 10_000);
      } catch (why) { b.replaceWith(el("span", { class: "no", "data-refused": "" }, String(why?.message ?? why))); return; }
      b.disabled = false;
    }
    async function show(e, pane) {
      free();
      pane.replaceChildren(el("p", { class: "n" }, `reading ${e.path}…`));
      try {
        const kind = IMAGES[/\.([a-z0-9]+)$/i.exec(e.path)?.[1]?.toLowerCase()];
        const bytes = await read(href, e, kind ? 8 * 1024 * 1024 : TEXT_MAX);
        const head = el("p", { class: "n", "data-tar-show": e.path }, e.path);
        if (kind && e.size <= 8 * 1024 * 1024) {
          url = URL.createObjectURL(new Blob([bytes], { type: kind }));
          pane.replaceChildren(head, el("img", { src: url, alt: e.path }));
        } else if (bytes.subarray(0, 8192).includes(0)) {
          pane.replaceChildren(head, el("p", { class: "n" }, "not a text file: download it to open it"));
        } else {
          pane.replaceChildren(head, el("pre", {}, words.decode(bytes)), ...(e.size > bytes.length ? [el("p", { class: "n" }, `the first ${size(bytes.length)} of ${size(e.size)}`)] : []));
        }
      } catch (why) { pane.replaceChildren(el("p", { class: "no", "data-refused": "" }, String(why?.message ?? why))); }
    }
    start.addEventListener("click", async () => {
      if (box.dataset.state === "read" || box.dataset.state === "refused") {
        free();
        box.dataset.state = "idle"; out.replaceChildren(); start.textContent = "look inside";
        return;
      }
      if (box.dataset.state !== "idle") return;
      box.dataset.state = "reading";
      start.textContent = "reading…";
      try {
        const { entries, cut } = await list(href);
        const root = { dirs: new Map(), files: [] };
        const dirOf = (parts) => parts.reduce((d, p) => { if (!d.dirs.has(p)) d.dirs.set(p, { dirs: new Map(), files: [] }); return d.dirs.get(p); }, root);
        for (const e of entries) {
          const parts = e.path.split("/");
          if (e.dir) dirOf(parts); else dirOf(parts.slice(0, -1)).files.push(e);
        }
        const pane = el("div");
        const fill = (d, into) => {
          for (const [name, sub] of [...d.dirs].sort((a, b) => a[0].localeCompare(b[0]))) {
            const inner = el("div"), det = el("details", {}, el("summary", {}, name + "/"), inner);
            // A folder's rows are made when it is first opened.
            det.addEventListener("toggle", () => { if (det.open && !inner.childNodes.length) fill(sub, inner); });
            into.append(det);
          }
          for (const e of d.files) {
            const name = e.path.split("/").pop();
            if (e.link) { into.append(el("div", { class: "row", "data-tar-file": e.path }, el("span", { class: "name" }, name), el("span", { class: "n" }, "a link"))); continue; }
            const look = el("button", { type: "button", class: "name" }, name), take = el("button", { type: "button", "data-action": "tar-download" }, "download");
            look.addEventListener("click", () => show(e, pane));
            take.addEventListener("click", () => save(e, take));
            into.append(el("div", { class: "row", "data-tar-file": e.path }, look, el("span", { class: "n" }, size(e.size)), take));
          }
        };
        const tree = el("div", { class: "tree" });
        fill(root, tree);
        const n = entries.filter((e) => !e.dir).length;
        out.replaceChildren(el("p", { class: "n" }, cut ? `the first ${ENTRIES} entries; there are more` : n === 1 ? "1 file" : `${n} files`), tree, pane);
        box.dataset.state = "read";
      } catch (why) { refuse(why); }
      start.textContent = "close";
    });
    return box;
  }
</script>

<script>
  let { href = "" } = $props();
  const draw = (node) => { node.replaceChildren(explorer(href)); };
</script>

{#key href}<div data-surface="tar-explorer" use:draw></div>{/key}
