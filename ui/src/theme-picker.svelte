<!-- theme-picker: the top bar's theme control. Pick a theme, or make one: a
     named copy of any theme whose colours are edited in place, each change
     worn at once. A theme is one of the bundle's own two schemes (light or
     dark: theme.css) and the tokens it paints over it. Themes are kept in
     this browser (`menger.themes`); no service is asked. The chosen theme is
     worn on the page's root — `data-theme` for the scheme, each painted token
     a custom property there — and left where the sign-in page reads its look
     (`menger.theme`, `menger.themes.site`), so that page wears it too.
     `wearSaved` is what a page with no top bar calls: agent-follow, which is
     on every page. On the sheet (`sheet`) it draws open and writes nothing. -->
<script module>
  export const uses = [];

  const KEY = "menger.themes";
  const WORN = "data-theme-worn";
  const HEX = /^#(?:[0-9a-f]{6}|[0-9a-f]{8})$/i;
  const TOKEN = /^--[a-z0-9-]{1,40}$/;
  const SWATCH = ["--bg", "--panel", "--ink", "--accent"];

  /** The tokens the editor shows first, by what they paint. */
  const PRIMARY = [
    ["Surfaces", [["--bg", "Page"], ["--panel", "Bars and panels"], ["--card", "Controls and menus"], ["--hover", "Hover"], ["--row-sel", "Selected row"], ["--sel", "Pressed"]]],
    ["Text", [["--ink", "Text"], ["--muted", "Labels"]]],
    ["Lines", [["--line", "Hairlines"], ["--tree-line", "Tree lines"]]],
    ["Accent", [["--accent", "Links and ids"], ["--focus", "Focus ring"]]],
  ];
  const FIRST = new Set(PRIMARY.flatMap(([, tokens]) => tokens.map(([name]) => name)));

  /** The themes every browser has. `base: null` follows the device. */
  const BUILT_IN = [
    { id: "system", name: "System", base: null, colors: {} },
    { id: "light", name: "Light", base: "light", colors: {} },
    { id: "dark", name: "Dark", base: "dark", colors: {} },
    // Black is the bundle's dark scheme (theme.toml), so Dark and System on a dark device are black. The
    // entry stays for the browsers that chose it. Warm dark is the dark scheme as it was before.
    { id: "black", name: "Black", base: "dark", colors: {} },
    { id: "warm-dark", name: "Warm dark", base: "dark", colors: {
      "--bg": "#161513", "--panel": "#161513", "--card": "#211f1c", "--hover": "#262420", "--sel": "#2d2a26", "--row-sel": "#38342e", "--skeleton": "#2d2a26", "--line": "#3a3732", "--tree-line": "#3a3732" } },
  ];

  const newId = () => "t-" + Array.from(crypto.getRandomValues(new Uint8Array(6)), (n) => n.toString(16).padStart(2, "0")).join("");

  /** A theme as it may be kept: a known shape, token names and hex colours only. */
  function clean(t) {
    if (!t || typeof t !== "object" || typeof t.id !== "string" || !/^t-[0-9a-f]{12}$/.test(t.id)) return null;
    const colors = {};
    if (t.colors && typeof t.colors === "object") {
      for (const [name, value] of Object.entries(t.colors).slice(0, 200)) {
        if (TOKEN.test(name) && typeof value === "string" && HEX.test(value)) colors[name] = value.toLowerCase();
      }
    }
    const name = typeof t.name === "string" && t.name.trim() ? t.name.trim().slice(0, 40) : "Untitled";
    return { id: t.id, name, base: t.base === "light" ? "light" : "dark", colors };
  }

  function saved() {
    try {
      const v = JSON.parse(localStorage.getItem(KEY));
      if (v && typeof v === "object" && !Array.isArray(v)) {
        const custom = Array.isArray(v.custom) ? v.custom.map(clean).filter(Boolean).slice(0, 40) : [];
        return { selected: typeof v.selected === "string" ? v.selected : "system", custom };
      }
    } catch { /* Storage is optional. */ }
    return { selected: "system", custom: [] };
  }

  const themeOf = (kept) => [...BUILT_IN, ...kept.custom].find((t) => t.id === kept.selected) ?? BUILT_IN[0];

  /** Wear `theme` on the page's root, and leave it where the sign-in page reads it. */
  function wear(theme) {
    const root = document.documentElement;
    for (const name of (root.getAttribute(WORN) ?? "").split(" ")) if (TOKEN.test(name)) root.style.removeProperty(name);
    if (theme.base === "light" || theme.base === "dark") root.setAttribute("data-theme", theme.base);
    else root.removeAttribute("data-theme");
    const worn = [];
    for (const [name, value] of Object.entries(theme.colors ?? {})) {
      if (!TOKEN.test(name) || !HEX.test(value)) continue;
      root.style.setProperty(name, value);
      worn.push(name);
    }
    if (worn.length) root.setAttribute(WORN, worn.join(" "));
    else root.removeAttribute(WORN);
    try {
      if (theme.base) localStorage.setItem("menger.theme", theme.base);
      else localStorage.removeItem("menger.theme");
      if (worn.length) localStorage.setItem("menger.themes.site", worn.map((name) => name + ": " + theme.colors[name]).join("; "));
      else localStorage.removeItem("menger.themes.site");
    } catch { /* Storage is optional. */ }
  }

  let following = false;
  /** Wear the theme this browser keeps, and follow another tab's choice. */
  export function wearSaved() {
    wear(themeOf(saved()));
    if (following) return;
    following = true;
    addEventListener("storage", (e) => { if (e.key === KEY) wear(themeOf(saved())); });
  }

  /** Every colour token theme.css declares, in its order. */
  function declared() {
    try {
      for (const s of document.styleSheets) {
        let rules;
        try { rules = s.cssRules; } catch { continue; }
        for (const rule of rules) {
          if (rule.selectorText !== ":root" || !rule.style?.getPropertyValue("--bg")) continue;
          return Array.from(rule.style).filter((name) => name.startsWith("--") && HEX.test(rule.style.getPropertyValue(name).trim()));
        }
      }
    } catch { /* A sheet that cannot be read names no token. */ }
    return [];
  }
</script>

<script>
  import { onMount, tick } from "svelte";

  let { sheet = null } = $props();
  let kept = $state(sheet ? { selected: "black", custom: [] } : saved());
  let open = $state(!!sheet);
  let device = $state("light");
  let extra = $state([]);
  let incoming = $state("");
  let refused = $state("");
  let copied = $state(false);
  let button = $state(null);
  let panel = $state(null);
  let nameField = $state(null);
  let lightProbe = $state(null);
  let darkProbe = $state(null);

  const themes = $derived([...BUILT_IN, ...kept.custom]);
  const current = $derived(themes.find((t) => t.id === kept.selected) ?? BUILT_IN[0]);
  const mine = $derived(kept.custom.some((t) => t.id === current.id));
  const shared = $derived(mine ? JSON.stringify({ name: current.name, base: current.base, colors: current.colors }) : "");

  /** What `name` is in a scheme of the bundle's own, read off a probe that wears it. */
  function schemeValue(base, name) {
    const probe = (base ?? device) === "dark" ? darkProbe : lightProbe;
    return probe ? getComputedStyle(probe).getPropertyValue(name).trim() : "";
  }
  const valueOf = (theme, name) => theme.colors[name] ?? schemeValue(theme.base, name);

  function commit() {
    if (sheet) return;
    try { localStorage.setItem(KEY, JSON.stringify(kept)); } catch { /* worn for this page all the same */ }
    wear(current);
  }
  function uniqueName(want) {
    const names = new Set(themes.map((t) => t.name));
    if (!names.has(want)) return want;
    for (let i = 2; ; i++) if (!names.has(want + " " + i)) return want + " " + i;
  }
  function choose(id) {
    kept.selected = id;
    refused = "";
    commit();
  }
  /** A copy of the theme chosen, which can be edited. */
  function copy() {
    const from = current;
    const theme = { id: newId(), name: uniqueName(from.base ? from.name + " copy" : "My theme"), base: from.base ?? device, colors: { ...from.colors } };
    kept.custom.push(theme);
    kept.selected = theme.id;
    commit();
    tick().then(() => { nameField?.focus(); nameField?.select(); });
  }
  function remove() {
    const id = current.id;
    kept.custom = kept.custom.filter((t) => t.id !== id);
    kept.selected = "system";
    commit();
  }
  const editing = () => kept.custom.find((t) => t.id === kept.selected);
  function rename(value) {
    const theme = editing();
    if (!theme) return;
    theme.name = value.slice(0, 40) || "Untitled";
    commit();
  }
  function rebase(base) {
    const theme = editing();
    if (!theme) return;
    theme.base = base;
    commit();
  }
  /** Paint `name` with `value` in the theme being edited; false when it is no colour. */
  function paint(name, value, keepAlpha) {
    const theme = editing();
    if (!theme) return false;
    let colour = value.toLowerCase();
    if (keepAlpha) {
      const was = valueOf(theme, name);
      if (was.length === 9) colour += was.slice(7);
    }
    if (!HEX.test(colour)) return false;
    theme.colors[name] = colour;
    commit();
    return true;
  }
  function unpaint(name) {
    const theme = editing();
    if (!theme) return;
    delete theme.colors[name];
    commit();
  }
  async function copyOut() {
    try {
      await navigator.clipboard.writeText(shared);
      copied = true;
      setTimeout(() => (copied = false), 1500);
    } catch { /* the field can still be selected by hand */ }
  }
  function takeIn() {
    try {
      const theme = clean({ ...JSON.parse(incoming), id: newId() });
      if (!theme) throw new Error("no theme");
      theme.name = uniqueName(theme.name);
      kept.custom.push(theme);
      kept.selected = theme.id;
      incoming = "";
      refused = "";
      commit();
    } catch {
      refused = "That is not a theme. Paste what Copy gave.";
    }
  }
  function escape(e) {
    if (e.key !== "Escape" || sheet) return;
    open = false;
    button?.focus();
  }

  onMount(() => {
    extra = declared().filter((name) => !FIRST.has(name));
    if (sheet) return;
    const dark = matchMedia("(prefers-color-scheme: dark)");
    const moved = () => (device = dark.matches ? "dark" : "light");
    const stored = (e) => { if (e.key === KEY) kept = saved(); };
    const away = (e) => { if (open && !panel?.contains(e.target) && !button?.contains(e.target)) open = false; };
    moved();
    wearSaved();
    dark.addEventListener("change", moved);
    addEventListener("storage", stored);
    addEventListener("pointerdown", away, true);
    return () => {
      dark.removeEventListener("change", moved);
      removeEventListener("storage", stored);
      removeEventListener("pointerdown", away, true);
    };
  });
</script>

{#snippet row(name, label)}
  <div class="tp-row" data-token={name} data-painted={current.colors[name] ? "" : undefined}>
    <span class="tp-row-lbl">{label}</span>
    <input type="color" aria-label={label} value={valueOf(current, name).slice(0, 7)} oninput={(e) => paint(name, e.currentTarget.value, true)}/>
    <input type="text" class="tp-hex" aria-label={label + ", as hex"} value={valueOf(current, name)} maxlength="9" spellcheck="false" autocomplete="off"
           onchange={(e) => { if (!paint(name, e.currentTarget.value.trim())) e.currentTarget.value = valueOf(current, name); }}/>
    <button type="button" class="tp-reset" title="back to the scheme's own colour" disabled={!current.colors[name]} onclick={() => unpaint(name)}>reset</button>
  </div>
{/snippet}

<span class="theme-picker" class:sample={!!sheet} data-surface="theme-picker">
  <span class="tp-probe" data-plexus-theme="light" bind:this={lightProbe}></span>
  <span class="tp-probe" data-plexus-theme="dark" bind:this={darkProbe}></span>
  <button class="tp-toggle" type="button" bind:this={button} data-action="theme.open" aria-haspopup="dialog" aria-expanded={open ? "true" : "false"}
          title={"theme: " + current.name} disabled={!!sheet} onclick={() => (open = !open)} onkeydown={escape}>
    <span class="tp-dot" aria-hidden="true" style:background={valueOf(current, "--bg")} style:border-color={valueOf(current, "--accent")}></span>
    <span class="tp-lbl">theme</span>
  </button>
  {#if open}
    <div class="tp-panel" role="dialog" aria-label="Theme" tabindex="-1" bind:this={panel} onkeydown={escape} data-theme-panel>
      <div class="tp-list" role="radiogroup" aria-label="Themes">
        {#each themes as t (t.id)}
          <button type="button" class="tp-theme" role="radio" aria-checked={t.id === current.id ? "true" : "false"} data-theme-id={t.id} onclick={() => choose(t.id)}>
            <span class="tp-swatch" aria-hidden="true">{#each SWATCH as name}<i style:background={valueOf(t, name)}></i>{/each}</span>
            <span class="tp-name">{t.name}</span>
            {#if t.id.startsWith("t-")}<span class="tp-kind">yours</span>{/if}
          </button>
        {/each}
      </div>
      {#if mine}
        <div class="tp-edit" data-theme-editor>
          <label class="tp-field"><span>Name</span>
            <input type="text" bind:this={nameField} value={current.name} maxlength="40" spellcheck="false" autocomplete="off" onchange={(e) => rename(e.currentTarget.value.trim())}/>
          </label>
          <div class="tp-field" role="group" aria-label="The scheme under it"><span>Scheme</span>
            <span class="tp-seg">
              {#each ["light", "dark"] as base}
                <button type="button" aria-pressed={current.base === base ? "true" : "false"} onclick={() => rebase(base)}>{base}</button>
              {/each}
            </span>
          </div>
          {#each PRIMARY as [group, tokens]}
            <fieldset class="tp-group"><legend>{group}</legend>
              {#each tokens as [name, label]}{@render row(name, label)}{/each}
            </fieldset>
          {/each}
          {#if extra.length}
            <details class="tp-more"><summary>Every other colour ({extra.length})</summary>
              {#each extra as name}{@render row(name, name.slice(2))}{/each}
            </details>
          {/if}
          <details class="tp-more"><summary>Move it to another browser</summary>
            <div class="tp-share">
              <input type="text" readonly aria-label="This theme, as text" value={shared} onfocus={(e) => e.currentTarget.select()}/>
              <button type="button" onclick={copyOut}>{copied ? "copied" : "copy"}</button>
            </div>
          </details>
          <div class="tp-actions">
            <button type="button" data-action="theme.copy" onclick={copy}>Duplicate</button>
            <button type="button" class="tp-danger" data-action="theme.delete" onclick={remove}>Delete</button>
          </div>
        </div>
      {:else}
        <p class="tp-hint">A built-in theme stays as it is. A copy of it is yours to change.</p>
        <div class="tp-actions">
          <button type="button" data-action="theme.copy" disabled={!!sheet} onclick={copy}>Customize {current.name}</button>
        </div>
      {/if}
      <details class="tp-more"><summary>Bring a theme in</summary>
        <div class="tp-share">
          <input type="text" aria-label="A theme, as text" placeholder="paste a theme's text" bind:value={incoming} disabled={!!sheet} spellcheck="false" autocomplete="off"/>
          <button type="button" disabled={!!sheet || !incoming.trim()} onclick={takeIn}>add</button>
        </div>
        {#if refused}<small class="tp-refused" role="alert">{refused}</small>{/if}
      </details>
    </div>
  {/if}
</span>

<style>
  .theme-picker { position: relative; display: inline-flex; font-family: var(--font-text); }
  .tp-probe { display: none; }
  .tp-toggle { display: inline-flex; gap: 6px; align-items: center; padding: 3px 8px; font-size: 13px; color: var(--muted); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; }
  .tp-toggle:hover:not(:disabled), .tp-toggle:global([data-sheet~=hover]) { color: var(--ink); background: var(--hover); }
  .tp-toggle:disabled, .tp-toggle:global([data-sheet~=disabled]) { cursor: default; }
  .tp-dot { flex: none; width: 13px; height: 13px; border: 2px solid var(--line); border-radius: 50%; }
  .tp-panel { position: absolute; right: 0; top: calc(100% + 6px); z-index: 40; display: flex; flex-direction: column; gap: 10px; width: 330px; max-width: calc(100vw - 24px); max-height: min(78vh, 660px); overflow-y: auto; padding: 10px; font-size: 13px; line-height: 1.4; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); box-shadow: 0 8px 24px var(--shadow); }
  .sample .tp-panel { position: relative; top: 0; margin-top: 6px; max-height: none; box-shadow: none; }
  .sample { flex-direction: column; align-items: flex-start; }
  .tp-panel button, .tp-panel input[type="text"] { font: inherit; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius); }
  .tp-panel button { padding: 3px 9px; cursor: pointer; }
  .tp-panel button:hover:not(:disabled), .tp-panel button:global([data-sheet~=hover]) { background: var(--hover); }
  .tp-panel button:disabled, .tp-panel button:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; }
  .tp-panel input[type="text"] { min-width: 0; padding: 3px 7px; }
  .tp-toggle:focus-visible, .tp-panel button:focus-visible, .tp-panel input:focus-visible, .tp-panel summary:focus-visible,
  .tp-toggle:global([data-sheet~=focus]), .tp-panel button:global([data-sheet~=focus]), .tp-panel input:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .tp-list { display: flex; flex-direction: column; gap: 2px; }
  .tp-panel .tp-theme { display: flex; gap: 9px; align-items: center; padding: 5px 7px; text-align: left; background: none; border-color: transparent; }
  .tp-panel .tp-theme[aria-checked="true"], .tp-panel .tp-theme:global([data-sheet~=checked]) { background: var(--row-sel); border-color: var(--line); box-shadow: inset 3px 0 0 var(--accent); }
  .tp-swatch { display: inline-flex; flex: none; overflow: hidden; border: var(--border) solid var(--line); border-radius: var(--radius); }
  .tp-swatch i { width: 13px; height: 18px; }
  .tp-name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
  .tp-kind { font-size: 13px; color: var(--muted); }
  .tp-edit { display: flex; flex-direction: column; gap: 9px; padding-top: 10px; border-top: var(--border) solid var(--line); }
  .tp-field { display: flex; gap: 8px; align-items: center; }
  .tp-field > span:first-child { flex: none; width: 4.5em; font-size: 13px; color: var(--muted); }
  .tp-field input { flex: 1; }
  .tp-seg { display: inline-flex; gap: 4px; }
  .tp-panel .tp-seg button[aria-pressed="true"], .tp-panel .tp-seg button:global([data-sheet~=checked]) { color: var(--accent); background: var(--sel); border-color: var(--accent); }
  .tp-group { display: flex; flex-direction: column; gap: 4px; min-width: 0; margin: 0; padding: 0; border: 0; }
  .tp-group legend, .tp-more summary { padding: 0; font-size: 13px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--muted); }
  .tp-more summary { cursor: pointer; }
  .tp-more[open] summary { margin-bottom: 6px; }
  .tp-row { display: grid; grid-template-columns: minmax(0, 1fr) 34px 7.2em auto; gap: 6px; align-items: center; margin-bottom: 4px; }
  .tp-row-lbl { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tp-row[data-painted] .tp-row-lbl { font-weight: 600; }
  .tp-row input[type="color"] { width: 34px; height: 24px; padding: 0; background: none; border: var(--border) solid var(--line); border-radius: var(--radius); cursor: pointer; }
  .tp-panel .tp-hex { width: 100%; font-family: monospace; font-size: 13px; }
  .tp-panel .tp-reset { padding: 2px 6px; font-size: 13px; color: var(--muted); }
  .tp-share { display: flex; gap: 6px; }
  .tp-share input { flex: 1; }
  .tp-actions { display: flex; gap: 6px; justify-content: flex-end; }
  .tp-panel .tp-danger { color: var(--muted); }
  .tp-hint { margin: 0; font-size: 13px; color: var(--muted); }
  .tp-refused { display: block; margin-top: 5px; color: var(--muted); }
  @media (max-width: 900px) {
    .tp-lbl { display: none; }
  }
  @media (max-width: 640px) {
    .tp-panel { position: fixed; left: 12px; right: 12px; top: 48px; width: auto; max-width: none; max-height: calc(100dvh - 64px); }
    .sample .tp-panel { position: relative; left: auto; right: auto; top: 0; }
  }
  @media (prefers-reduced-motion: no-preference) {
    .tp-toggle, .tp-panel button { transition: background-color var(--motion-fast) var(--ease), color var(--motion-fast) var(--ease); }
  }
</style>
