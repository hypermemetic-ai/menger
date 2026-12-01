<!-- LAYERS-35: a project kept as one file — what code-ide and flow-trace read when the code is not a public
     repository on GitHub. The owner, 2026-12-01: "we need a way of saving files like scripts and projects and
     then loading them into our ide component". Saving is the media service's, as it is for any file:
       git archive --format=tar HEAD | base64 -w0 > project.b64
       synapse … menger media put --data @project.b64 --name plexus-ui-2.tar --ticket LAYERS-35
     and what it answers, `media:<hash>`, is what a tag names (`<code-ide files="media:<hash>">`).
     A kept file that is a tar (ustar, as `git archive` and `tar` write it; gzipped or not) is a project: its
     regular files are the tree. Any other kept file is a project of one file, under its own name: a script.
     It is read once a page (`media.get`, the reader's own grant on the ticket it was put for), by hash, so it
     never moves: the hash is what code-ide shows where a repository has its commit.
     `project(bus, hash)` answers `{ hash, name, bytes, entries, read(path) }` (`entries` as `code.tree`'s,
     `read` as `code.read`'s answers) or `{ error }` as a refusal code-ide can say. A module alone: no markup. -->
<script module>
  export const suite = "ide";
  export const uses = ["media.get"];

  const MEDIA = /^(?:media:)?([0-9a-f]{64})$/i;
  /** `media:<hash>` or the hash alone → the hash, lower-cased; null when it names no kept file. */
  export const keptHash = (text) => MEDIA.exec(String(text ?? "").trim())?.[1]?.toLowerCase() ?? null;

  const ascii = (bytes, from, to) => {
    let end = from;
    while (end < to && bytes[end] !== 0) end++;
    return new TextDecoder().decode(bytes.subarray(from, end));
  };
  /** A pax record block (`<len> <key>=<value>\n`…) → its keys. */
  function pax(bytes) {
    const out = {};
    const text = new TextDecoder().decode(bytes);
    let at = 0;
    while (at < text.length) {
      const space = text.indexOf(" ", at);
      const length = Number(text.slice(at, space));
      if (!(length > 0)) break;
      const record = text.slice(space + 1, at + length - 1);
      const eq = record.indexOf("=");
      if (eq > 0) out[record.slice(0, eq)] = record.slice(eq + 1);
      at += length;
    }
    return out;
  }
  /** A tar's regular files, `[{ path, bytes: Uint8Array }]`; null when the bytes are no tar. */
  export function untar(bytes) {
    if (bytes.length < 512 || ascii(bytes, 257, 262) !== "ustar") return null;
    const files = [];
    let at = 0, long = null;
    while (at + 512 <= bytes.length) {
      const name = ascii(bytes, at, at + 100);
      if (!name && bytes[at + 156] === 0) break;
      const size = parseInt(ascii(bytes, at + 124, at + 136).trim() || "0", 8) || 0;
      const kind = String.fromCharCode(bytes[at + 156] || 48);
      const prefix = ascii(bytes, at + 345, at + 500);
      const body = bytes.subarray(at + 512, at + 512 + size);
      if (kind === "x") long = pax(body).path ?? null;         // the next entry's path, when it is past 100 bytes
      else if (kind === "0") {
        const path = (long ?? (prefix ? `${prefix}/${name}` : name)).replace(/^\.\//, "");
        if (path && !path.split("/").includes("..")) files.push({ path, bytes: body });
        long = null;
      } else if (kind !== "g") long = null;
      at += 512 + Math.ceil(size / 512) * 512;
    }
    return files;
  }
  async function gunzip(bytes) {
    const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
    return new Uint8Array(await new Response(stream).arrayBuffer());
  }
  const utf8 = new TextDecoder("utf-8", { fatal: true });
  const textOf = (bytes) => { try { return utf8.decode(bytes); } catch { return null; } };

  // What the page holds, shared by every view on it: a project a hash. On the page itself, since each
  // component that imports this module is bundled with its own copy of it (code-ide and flow-trace both).
  const PROJECTS = (globalThis[Symbol.for("menger.code-ide-kept")] ??= new Map());
  /** The project a kept file is, read once a page. */
  export function project(b, hash) {
    let p = PROJECTS.get(hash);
    if (!p) {
      p = load(b, hash);
      PROJECTS.set(hash, p);
      p.then((it) => { if (it.error) PROJECTS.delete(hash); });
    }
    return p;
  }
  async function load(b, hash) {
    let r;
    try { r = await b.call("media.get", { hash }); } catch (e) { return { error: { type: "error", message: String(e?.message ?? e) } }; }
    const events = Array.isArray(r) ? r : (r?.events ?? []);
    const kept = events.find((e) => e?.type === "media");
    if (!kept) {
      const said = events.find((e) => e?.type === "not_found" || e?.type === "refused" || e?.type === "error");
      if (said?.type === "refused") return { error: { type: "refused", reason: said.reason ?? "too_large", message: said.message ?? "" } };
      return { error: { type: "refused", reason: "not_kept_file", message: said?.message ?? r?.message ?? `no kept file ${hash.slice(0, 8)} that you may read` } };
    }
    let bytes = Uint8Array.from(atob(kept.data), (c) => c.charCodeAt(0));
    if (bytes[0] === 0x1f && bytes[1] === 0x8b) {
      try { bytes = await gunzip(bytes); } catch { /* as kept */ }
    }
    const tar = untar(bytes);
    const list = tar ?? [{ path: String(kept.name || `${hash.slice(0, 8)}`).split("/").pop(), bytes }];
    const files = new Map(list.map((f) => [f.path, f.bytes]));
    const stem = String(kept.name ?? "").replace(/\.(tar\.gz|tgz|tar)$/i, "");
    return {
      hash,
      name: stem,
      bytes: list.reduce((n, f) => n + f.bytes.length, 0),
      entries: [...files.keys()].sort().map((path) => ({ path, kind: "file", bytes: files.get(path).length })),
      read(path) {
        const body = files.get(path);
        if (!body) return { type: "not_found", path };
        const text = textOf(body);
        if (text == null) return { type: "binary", path, bytes: body.length };
        return { type: "file", path, bytes: body.length, lines: text.split("\n").length - (text.endsWith("\n") ? 1 : 0), text };
      },
    };
  }
</script>
