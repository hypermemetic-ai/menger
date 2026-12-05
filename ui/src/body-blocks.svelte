<!-- Split a ticket body or a conversation message into the same Markdown, custom tag and framed page pieces. -->
<script module>
  import { PAGE_TAG, WHOLE, fencePage, pageEnd, pageSpec, holdsRaw } from "./m-mockup.svelte";
  import { openName, closeLine, tagSpans } from "./tag-source.svelte";

  export const uses = [];

  // V2-24: `](media:<64 hex>)` → `](<origin>/media/<hash>)`, the hash lower-cased.
  const MEDIA = /\]\(\s*media:([0-9a-fA-F]{64})\s*\)/g;
  const origin = () => (typeof location === "object" && location?.origin) || "";
  export const mediaLinks = (md) => String(md ?? "").replace(MEDIA, (_, hash) => `](${origin()}/media/${hash.toLowerCase()})`);

  const FENCE = /^ {0,3}(`{3,}|~{3,})/;
  // EDITOR-22: a tag's attributes, a quoted value holding a `>` too (`summary="a -> b"`).
  const ATTRS = `(?:\\s(?:[^>"']|"[^"]*"|'[^']*')*)?`;
  const HOUSE_OPEN = new RegExp(`^<(m-[a-z0-9-]+)${ATTRS}>\\s*$`);
  const LIST = /^ {0,3}(?:[-*+]|\d{1,9}[.)])(?:\s|$)/;
  const REF = /^ {0,3}\[[^\]]+\]:\s*\S/;
  const ELEMENT_LINE = new RegExp(`^\\s*<(m-[a-z0-9-]+)${ATTRS}>.*<\\/\\1>\\s*$`);
  /** EDITOR-22: a piece that is one `<m-details>` whole — its open tag, what it holds, its close. */
  const DETAILS = new RegExp(`^(<m-details${ATTRS}>)([^]*)(<\\/m-details>)\\s*$`);
  const blank = (l) => l.trim() === "";
  /** COMPS-16: the line after the close of the block-form tag opened on line `i` (tag-source), if it closes before `hi`; else -1. */
  function srcEnd(lines, i, hi) {
    const name = openName(lines[i]);
    if (!name) return -1;
    const z = closeLine(lines, i, name);
    return z > 0 && z <= hi ? z : -1;
  }

  /** The line after the fence opened at `i` closes (or the end). */
  function fenceEnd(lines, i) {
    const m = FENCE.exec(lines[i]);
    const ch = m[1][0], len = m[1].length;
    for (let k = i + 1; k < lines.length; k++) {
      const c = /^ {0,3}(`{3,}|~{3,})\s*$/.exec(lines[k]);
      if (c && c[1][0] === ch && c[1].length >= len) return k + 1;
    }
    return lines.length;
  }
  /** The line after the close of the house mark opened at `i`, or -1 when it never closes. */
  function houseEnd(lines, i, tag) {
    const open = new RegExp(`^<${tag}${ATTRS}>\\s*$`), close = new RegExp(`^</${tag}>\\s*$`);
    let depth = 0;
    for (let k = i; k < lines.length; k++) {
      if (k > i && FENCE.test(lines[k])) { k = fenceEnd(lines, k) - 1; continue; }
      if (open.test(lines[k])) depth++;
      else if (close.test(lines[k]) && --depth === 0) return k + 1;
    }
    return -1;
  }

  /** `src` as its blocks: `[{ from, to, text, part }]`, offsets into `src`, `to` the end of the block's last
   *  line (the blank lines between blocks belong to none). A block is what a blank line ends, but a fence
   *  is whole, a house mark is whole from its open line to its close, a comment to its `-->`, and a line
   *  indented, or a list's next item, after blank lines joins the block before it — merging never
   *  changes what the markdown draws; splitting could. */
  export function blocks(src, raw = true) {
    const text = String(src ?? "");
    const lines = text.split("\n");
    const at = [0];
    for (const l of lines) at.push(at[at.length - 1] + l.length + 1);
    const out = [];
    // EDITOR-14: a body that is a whole page is one piece, drawn as one frame.
    if (WHOLE.test(text)) {
      const from = text.length - text.trimStart().length;
      return [{ from, to: text.length, text: text.slice(from), part: false, page: true }];
    }
    scan(lines, at, text, 0, lines.length, null, out);
    // COMPS-16: a tag's place among the body's tags of its name — tag-source's count, the one a save finds it by.
    if (out.some((p) => p.src)) {
      const spans = new Map(tagSpans(text).map((s) => [s.from, s]));
      for (const p of out) if (p.src) { const s = spans.get(p.from); if (s && s.name === p.src.name) p.src.n = s.n; }
    }
    // EDITOR-14: raw HTML anywhere (outside code and page blocks): the body is one piece, framed whole.
    if (raw && out.some((p) => !p.page && !p.src && !FENCE.test(p.text) && !/^(?: {4}|\t)/.test(p.text) && holdsRaw(p.text))) {
      const from = out[0].from;
      return [{ from, to: text.length, text: text.slice(from), part: false, page: true, raw: true }];
    }
    return out;
  }

  /** Whether lines [lo, hi) hold a page (EDITOR-14), outside fences. */
  function holdsPage(lines, lo, hi) {
    for (let k = lo; k < hi; k++) {
      if (PAGE_TAG.test(lines[k])) return true;
      if (FENCE.test(lines[k])) { if (fencePage(lines[k].replace(FENCE, ""))) return true; k = fenceEnd(lines, k) - 1; }
    }
    return false;
  }

  /** The pieces of lines [lo, hi) into `out`; `wrap` the house mark around them, when they are inside one
   *  (EDITOR-9: a house mark is its open line, its inner pieces and its close line, each its own piece —
   *  `h: "open" | "mid" | "close"`, the mark's lines as `wrap` — so the caret reveals one line of it and
   *  the rest stays drawn as one card). */
  function scan(lines, at, text, lo, hi, wrap, out) {
    const piece = (a, z, extra) => {
      while (z > a + 1 && blank(lines[z - 1])) z--;
      const t = text.slice(at[a], at[z] - 1);
      // EDITOR-22: a piece that is one `<m-details>` (not one inside another mark's piece) is a fold, `det`.
      const det = !wrap && DETAILS.test(t) ? { det: true } : {};
      out.push({ from: at[a], to: at[z] - 1, text: t, part: false, ...(wrap ? { h: "mid", wrap } : {}), ...det, ...extra });
    };
    let i = lo;
    while (i < hi) {
      if (blank(lines[i])) { i++; continue; }
      const start = i;
      let end;
      // EDITOR-14: a page element is one piece, from its open tag to its close (the page's blank lines inside it).
      if (PAGE_TAG.test(lines[i])) { const z = Math.min(pageEnd(lines, i), hi); piece(i, z, { page: true }); i = z; continue; }
      const house = HOUSE_OPEN.exec(lines[i]);
      const closes = house ? houseEnd(lines, i, house[1]) : -1;
      if (FENCE.test(lines[i])) { piece(i, Math.min(fenceEnd(lines, i), hi), fencePage(lines[i].replace(FENCE, "")) ? { page: true } : undefined); i = fenceEnd(lines, i); continue; }
      // COMPS-16: a tag in block form (its open line and its close line each alone, tag-source) is one piece,
      // whole, its blank lines too — `src`, so its component is handed its own source (`blocks()` gives its place).
      const tagEnd = srcEnd(lines, i, hi);
      if (tagEnd > 0) { piece(i, tagEnd, { src: { name: openName(lines[i]) } }); i = tagEnd; continue; }
      if (house && closes > 0 && closes <= hi) {
        const own = { open: lines[i], close: lines[closes - 1], tag: house[1] };
        // A mark inside a mark: one piece, drawn whole inside its parent — unless it holds a page (a mockup in a
        // decision's option), which is then its own piece, framed.
        if (wrap && !holdsPage(lines, i + 1, closes - 1)) { piece(i, closes); i = closes; continue; }
        // EDITOR-22: a fold is one piece, whole — its line and what it opens to drawn together, so opening it
        // is the drawing's own (in the editor, the caret's block shows all of its source) — unless it holds a
        // page, which is then split as any mark is.
        if (house[1] === "m-details" && !holdsPage(lines, i + 1, closes - 1)) { piece(i, closes); i = closes; continue; }
        out.push({ from: at[i], to: at[i + 1] - 1, text: lines[i], part: false, h: "open", wrap: own });
        scan(lines, at, text, i + 1, closes - 1, own, out);
        out.push({ from: at[closes - 1], to: at[closes] - 1, text: lines[closes - 1], part: false, h: "close", wrap: own });
        i = closes;
        continue;
      }
      if (/^ {0,3}<!--/.test(lines[i]) && !lines[i].includes("-->")) {
        end = i + 1;
        while (end < hi && !lines[end - 1].includes("-->")) end++;
        piece(i, end);
        i = end;
        continue;
      }
      end = i;
      while (end < hi && !blank(lines[end])) {
        if (end > i && FENCE.test(lines[end])) { end = Math.min(fenceEnd(lines, end), hi); continue; }
        if (end > i && srcEnd(lines, end, hi) > 0) break; // COMPS-16: a tag in block form starts its own piece
        end++;
      }
      // A continuation after blank lines: an indented line, or the next item of a list this block began.
      for (;;) {
        let k = end;
        while (k < hi && blank(lines[k])) k++;
        if (k === end || k >= hi) break;
        const indented = /^(?: {2,}|\t)\S/.test(lines[k]);
        const item = LIST.test(lines[start]) && LIST.test(lines[k]);
        if (!indented && !item) break;
        end = k;
        while (end < hi && !blank(lines[end])) {
          if (FENCE.test(lines[end].trimStart()) && end > k) { end = Math.min(fenceEnd(lines, end), hi); continue; }
          end++;
        }
      }
      // EDITOR-9: a list is drawn item by item — the smallest unit the caret reveals — each item its own
      // piece (the first `part: false`, the rest `part: true`, drawn without the gap between blocks).
      // EDITOR-9: and lines that are each one whole mark (`<m-option …></m-option>`, a stat, a step) are each
      // their own piece, the caret's line revealed and its neighbours drawn.
      const own = (l) => ELEMENT_LINE.exec(l);
      // (Stats stay one piece: a row of tiles side by side.)
      const lineByLine = end - start > 1 && lines.slice(start, end).every((l) => blank(l) || (own(l) && own(l)[1] !== "m-stat"));
      const items = lineByLine ? lines.slice(start, end).map((_, k) => [start + k, start + k + 1]).filter(([a]) => !blank(lines[a]))
        : LIST.test(lines[start]) ? listItems(lines, start, end) : underText(lines, start, end);
      items.forEach(([a, z], n) => piece(a, z, { part: n > 0 }));
      i = end;
    }
  }

  /** EDITOR-34: what may end a paragraph from the line under it — a bullet, or an ordered item numbered 1,
   *  with words (CommonMark's rule for a list that interrupts a paragraph). */
  const INTERRUPTS = /^ {0,3}(?:[-*+]|1[.)])\s+\S/;
  /** EDITOR-34: lines [start, end) that begin as text and hold a list begun right under a line of it (no blank
   *  line between): markdown ends the paragraph there, so the piece does — the text one piece, then the list
   *  item by item. `[[start, end]]` when no list begins inside; never in a fence, and never under a line of
   *  HTML, whose block runs to the blank line. */
  function underText(lines, start, end) {
    for (let k = start; k < end; k++) {
      if (FENCE.test(lines[k])) { k = fenceEnd(lines, k) - 1; continue; }
      if (/^\s*</.test(lines[k])) break;
      if (k > start && INTERRUPTS.test(lines[k])) return [[start, k], ...listItems(lines, k, end)];
    }
    return [[start, end]];
  }

  /** The items of the list on lines [start, end): each `[from, to)` line range, an item from a line
   *  with a marker at the list's own indent to the next such line. */
  function listItems(lines, start, end) {
    const indent = /^ */.exec(lines[start])[0].length;
    const marker = new RegExp(`^ {${indent}}(?:[-*+]|\\d{1,9}[.)])(?:\\s|$)`);
    const out = [];
    let a = start;
    for (let k = start + 1; k < end; k++) {
      if (FENCE.test(lines[k])) { k = fenceEnd(lines, k) - 1; continue; }
      if (marker.test(lines[k])) { out.push([a, k]); a = k; }
    }
    out.push([a, end]);
    return out;
  }

  /** The markdown a piece is drawn from: a house mark's open or close line its empty mark (the card's
   *  top or bottom), a piece inside one wrapped in the mark's own lines (the card's middle). */
  export function pieceSource(p) {
    // EDITOR-22: a fold's inside is markdown however it was written (its open and close each a line of their own).
    if (p.det) { const m = DETAILS.exec(p.text); if (m) return `${m[1]}\n\n${m[2].trim()}\n\n${m[3]}`; }
    // COMPS-16: a tag in block form holding a blank line is drawn as its open and close lines alone — the
    // markdown would end its HTML at the blank line and tear the tag; its component is handed its source.
    // COMPS-23: always so, whether or not it holds one — what is drawn for it never moves with its content,
    // so the tag's own save redraws nothing.
    const text = p.src && p.text.includes("\n") ? `${p.text.slice(0, p.text.indexOf("\n"))}\n${p.text.slice(p.text.lastIndexOf("\n") + 1)}` : p.text;
    if (!p.wrap) return text;
    if (p.h === "open" || p.h === "close") return `${p.wrap.open}\n\n${p.wrap.close}`;
    return `${p.wrap.open}\n\n${text}\n\n${p.wrap.close}`;
  }
  /** COMPS-3: the tag a page piece (`page: true`) is drawn as — `m-page` for a body framed whole (`raw`),
   *  `m-live` for `<m-live>` and ```live, else `m-mockup` (`<m-mockup>`, the page fences, a whole page). */
  export const pageTag = (p) => (p.raw ? "m-page" : pageSpec(p.text)?.kind === "live" ? "m-live" : "m-mockup");
  /** COMPS-3: a raw body's pieces as m-page frames them — each piece's text, whether it is a page, and the
   *  markdown it draws as here (its mark's lines around it, the body's references and media links). */
  export function rawPieces(src) {
    const d = refDefs(src);
    return blocks(src, false).map((p) => ({ text: p.text, page: !!p.page, md: mediaLinks(pieceSource(p)) + d }));
  }
  /** A piece's box: `blk`, `part` (a list's next item), `h-open | h-mid | h-close` (a card's piece). */
  export const pieceClass = (p) => ["blk", p.part ? "part" : "", p.h ? `h-${p.h}` : "", p.det ? "det" : ""].filter(Boolean).join(" ");

  /** The link reference definitions of `src` (`[name]: url`), outside fences: each block is drawn with them. */
  export function refDefs(src) {
    const lines = String(src ?? "").split("\n"), defs = [];
    for (let i = 0; i < lines.length; i++) {
      if (FENCE.test(lines[i])) { i = fenceEnd(lines, i) - 1; continue; }
      if (REF.test(lines[i])) defs.push(lines[i]);
    }
    return defs.length ? "\n\n" + defs.join("\n") + "\n" : "";
  }


  // Keep the Markdown reader's distinction between a declaration and an example
  // in code or a comment. Offsets are private to this read of this prose section.
  export function bodyQuestions(source, markdown) {
    if (!/<m-(?:input|decision)[\s>]/i.test(source)) return [];
    const attr = "data-pos-"+crypto.randomUUID();
    const marked = source.replace(/<m-(?:input|decision)(?=[\s>])|<\/m-(?:input|decision)\s*>/gi, (tag, offset) =>
      tag[1] === "/" ? '<m-end '+attr+'="'+(offset+tag.length)+'"></m-end>'+tag : tag+' '+attr+'="'+offset+'"');
    const template = document.createElement("template");
    template.innerHTML = markdown(marked);
    const questions = [];
    const words = el => el?.textContent.replace(/\s+/g," ").trim();
    for (const el of template.content.querySelectorAll("m-input["+attr+"],m-decision["+attr+"]")) {
      const own = selector => [...el.querySelectorAll(selector)].filter(child => child.closest("m-input,m-decision") === el);
      const end = own("m-end["+attr+"]")[0];
      if (!end) continue;
      const choices = own("m-option,m-choice");
      const kind = el.getAttribute("kind")?.trim().toLowerCase() || (choices.length ? "choice" : "text");
      if (!["choice","multi","text"].includes(kind)) continue;
      const options = [];
      for (const choice of choices) {
        const name = choice.getAttribute("name")?.trim(), label = words(choice);
        const declared = choice.getAttribute("value")?.trim();
        const value = declared || name || label;
        if (!value || options.some(o => o.value === value)) continue;
        options.push({value, label:(choice.localName === "m-choice" ? label : name || declared) || label || value,
          recommended:choice.hasAttribute("recommended")});
      }
      if (kind !== "text" && !options.length) continue;
      questions.push({legacy:el.localName === "m-input", from:Number(el.getAttribute(attr)), to:Number(end.getAttribute(attr)), input:{
        id:el.getAttribute("data-id")?.trim(), question:words(own("m-question")[0]), kind, options,
        recommendation:words(own("m-recommendation")[0]) || options.find(o => o.recommended)?.label
      }});
    }
    return questions;
  }
  const TASK = /^(\s*)([-*])\s+\[([ xX])\]\s+(\S.*)$/;

  /** `text` as rows, in order: a task `{ i, indent, done, num, label }` (`i` its line) or words `{ md }`; with
   *  `done` and `total`. */
  export function tasks(text) {
    const lines = String(text ?? "").split("\n");
    const rows = [];
    let done = 0, total = 0, literalEnd = 0, comment = false, list = false, offset = 0, run = [];
    const flush = () => { const md = run.join("\n").replace(/^\n+|\s+$/g, ""); if (md) rows.push({ md }); run = []; };
    lines.forEach((line, i) => {
      const from = offset;
      offset += line.length + 1;
      if (i >= literalEnd && !comment && FENCE.test(line)) literalEnd = fenceEnd(lines,i);
      if (i >= literalEnd && /^\s*<!--/.test(line)) comment = true;
      const literal = i < literalEnd || comment || (!list && /^(?: {4}|\t)/.test(line));
      if (comment && line.includes("-->")) comment = false;
      if (line.trim() && !/^\s/.test(line)) list = LIST.test(line) && !literal;
      const t = literal ? null : TASK.exec(line);
      if (!t) { run.push(line); return; }
      flush();
      const n = /^(\d+)[.)]\s+(.*)$/.exec(t[4]);
      const row = { i, line, from, indent: t[1].replace(/\t/g, "  ").length, done: t[3] !== " ", num: n ? n[1] : "", label: n ? n[2] : t[4] };
      total++;
      if (row.done) done++;
      rows.push(row);
    });
    flush();
    return { rows, done, total };
  }

  /** `text` with the box of line `i` ticked, or cleared when it was. */
  export function toggled(text, i) {
    const lines = String(text ?? "").split("\n");
    const t = TASK.exec(lines[i] ?? "");
    if (t) lines[i] = lines[i].replace(/\[([ xX])\]/, t[3] === " " ? "[x]" : "[ ]");
    return lines.join("\n");
  }

</script>

<script>
  import { markdown as renderLabel } from "plexus-ui/host";
  let { row: r, ontoggle = null, reason = "Read-only here. This task has no document to save to." } = $props();
  const reasonId = "task-"+crypto.randomUUID();
  let pending = $state(false), error = $state("");
  async function toggle() {
    if (!ontoggle || pending) return;
    pending = true;
    try { error = await ontoggle() || ""; }
    finally { pending = false; }
  }
</script>
{#if r}
      <div class="tasks-row" class:tasks-done={r.done} style:padding-left={`${Math.min(r.indent, 8) * 9}px`}>
        <button type="button" class="tasks-box" role="checkbox" aria-checked={r.done ? "true" : "false"} data-task={r.i} disabled={!ontoggle || pending} aria-describedby={ontoggle ? undefined : reasonId}
                aria-label={r.label} onclick={toggle}></button>
        {#if r.num}<span class="tasks-num">{r.num}.</span>{/if}
        <span class="tasks-label">{@html renderLabel(r.label)}</span>
      </div>
  {#if !ontoggle}<small class="task-reason" id={reasonId}>{reason}</small>{/if}
  {#if error}<small role="alert">{error}</small>{/if}
{/if}

<style>
  .tasks-row { display: flex; align-items: baseline; gap: 8px; min-width: 0; }
  .tasks-box { flex: none; align-self: center; width: 16px; height: 16px; padding: 0; background: var(--panel); border: var(--border) solid var(--muted); border-radius: var(--radius-xs); cursor: pointer; position: relative; }
  .tasks-box:hover, .tasks-box:global([data-sheet~=hover]) { border-color: var(--ink); }
  .tasks-box:focus-visible, .tasks-box:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 2px; }
  .tasks-box[aria-checked=true], .tasks-box:global([data-sheet~=checked]) { background: var(--live); border-color: var(--live); }
  .tasks-box[aria-checked=true]::after, .tasks-box:global([data-sheet~=checked])::after { content: ""; position: absolute; left: 4px; top: 1px; width: 4px; height: 8px; border: solid var(--panel); border-width: 0 2px 2px 0; transform: rotate(45deg); }
  .tasks-box:disabled, .tasks-box:global([data-sheet~=disabled]) { cursor: default; opacity: 0.7; }
  .tasks-num { flex: none; color: var(--muted); font-variant-numeric: tabular-nums; }
  .tasks-label { min-width: 0; }
  .tasks-done .tasks-label { color: var(--muted); text-decoration: line-through; }
  .tasks-label :global(p) { margin: 0; }
  .task-reason { color: var(--muted); }
</style>
