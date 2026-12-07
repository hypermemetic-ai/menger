<!-- NOTES-22: who reads a note or ticket: private, or anyone with its link (svelte/1). `note` or `ticket` names it.
     Closed it is one button saying which; open, it says what becomes public, its link, and the switch, which an
     admin of it alone may press (`shares.get`'s `may`). Marks: `[data-surface=share-control][data-public]`,
     `[data-action=share|publish|unpublish|copy]`, `[data-refused]`; the card's `[data-side=right|left]`, the edge
     of the button it hangs from. -->
<script module>
  export const uses = ["shares.get", "shares.publish", "shares.unpublish"];
</script>

<script>
  import { untrack } from "svelte";
  import { bus } from "plexus-ui/host";
  import { copyText } from "./ticket-links.svelte";
  let { note = null, ticket = null, sheet = null } = $props();
  const b = bus();
  const SHEET = { public: true, may: true, path: "/n/7k3mq2xa" };
  let share = $state(null);
  let open = $state(false);
  let busy = $state(false);
  let refused = $state("");
  let copied = $state("");
  let turn = 0;
  // Which edge of its button the card hangs from: the right one, unless the card would then reach past the
  // page's left edge (under the sidebar, when the button stands at the left of the page) and fits the other way.
  const CARD = 280;
  let side = $state("right");
  function toggle(ev) {
    if (!open) {
      const at = ev.currentTarget.getBoundingClientRect();
      const page = ev.currentTarget.closest("[data-slot=page]")?.getBoundingClientRect();
      const left = Math.max(0, page?.left ?? 0), right = Math.min(innerWidth, page?.right ?? innerWidth);
      const toLeft = at.right - left, toRight = right - at.left;
      side = toLeft >= CARD || toLeft >= toRight ? "right" : "left";
    }
    open = !open;
  }
  const s = $derived(sheet != null ? SHEET : share);
  const named = () => (note ? { note } : { ticket });
  const link = $derived(s ? location.origin + s.path : "");

  const CALLS = {
    get: (p) => b.call("shares.get", p),
    publish: (p) => b.call("shares.publish", p),
    unpublish: (p) => b.call("shares.unpublish", p),
  };
  async function ask(what, mine = ++turn) {
    busy = true; refused = "";
    const r = await CALLS[what](named()).catch((e) => ({ message: String(e?.message ?? e) }));
    if (mine !== turn) return;
    busy = false;
    const got = r.events?.find((e) => e.type === "share");
    if (got) share = got;
    else if (what !== "get") refused = String(r.message ?? r.events?.[0]?.message ?? "refused");
  }
  $effect(() => {
    const id = note ?? ticket;
    untrack(() => { share = null; open = false; turn++; if (id && sheet == null) ask("get"); });
  });
  async function copy() {
    copied = (await copyText(link).then(() => true, () => false)) ? "Copied" : "Could not copy";
    setTimeout(() => (copied = ""), 2000);
  }
</script>

{#if s}
  <span class="share" data-surface="share-control" data-public={s.public ? "" : undefined}>
    <button type="button" class="b" data-action="share" aria-expanded={open || sheet != null} onclick={toggle}>{s.public ? "public" : "share"}</button>
    {#if open || sheet != null}
      <div class="card" data-side={side} role="group" aria-label="Who can read this">
        {#if s.public}
          <p><b>Public.</b> Anyone with this link can read it.</p>
          <p class="link"><input readonly aria-label="the public link" value={link} onfocus={(ev) => ev.currentTarget.select()} /><button type="button" class="b" data-action="copy" onclick={copy}>{copied || "copy"}</button></p>
          {#if s.may}
            <button type="button" class="b" data-action="unpublish" disabled={busy} onclick={() => ask("unpublish")}>Make private</button>
            <p class="n">Its files become private too. Copies people already saved stay with them.</p>
          {/if}
        {:else}
          <p><b>Private.</b> Only people with access can read it.</p>
          {#if s.may}
            <button type="button" class="b" data-action="publish" disabled={busy} onclick={() => ask("publish")}>Make public</button>
            <p class="n">Anyone with the link will see its title, words and files{note ? ", and a picture of its slot" : ""}. Nothing else.</p>
          {:else}<p class="n">An admin can make it public.</p>{/if}
        {/if}
        {#if refused}<p data-refused role="alert">{refused}</p>{/if}
      </div>
    {/if}
  </span>
{/if}

<style>
  .share { position: relative; display: inline-block; font-family: var(--font-text); font-size: 13px; color: var(--ink); }
  .b { font: inherit; color: var(--ink); background: var(--card); border: var(--border) solid var(--line); border-radius: var(--radius); padding: 2px 9px; cursor: pointer; }
  .b:hover, .b:global([data-sheet~=hover]) { background: var(--hover); }
  .b:focus-visible, input:focus-visible, .b:global([data-sheet~=focus]) { outline: 2px solid var(--focus); outline-offset: 1px; }
  .b:disabled, .b:global([data-sheet~=disabled]) { color: var(--disabled); cursor: default; }
  .card { position: absolute; right: 0; top: calc(100% + 4px); z-index: 30; width: 280px; padding: 10px 12px; text-align: left; background: var(--panel); border: var(--border) solid var(--line); border-radius: var(--radius-lg); }
  .card[data-side=left] { right: auto; left: 0; }
  .card p { margin: 0 0 8px; }
  .link { display: flex; gap: 6px; }
  .link input { flex: 1; min-width: 0; font: inherit; color: var(--ink); background: var(--bg); border: var(--border) solid var(--line); border-radius: var(--radius); padding: 2px 6px; }
  .card .n { margin: 8px 0 0; color: var(--muted); }
  [data-refused] { color: var(--warn); }
</style>
