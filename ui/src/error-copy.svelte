<!-- error-copy: a press on an error copies it. Whatever says that something went wrong (`[data-refused]`, `[role=alert]`,
     `[data-failure]`, a slot's frame that could not draw) is copied whole by one click: its words, or its `data-copy`
     when it carries more than it shows; then the component it stands in, the page, the interface's version and the
     time. A press on a control inside it is that control's, and a press that ends a selection is the selection's.
     Copied, the error says so for a moment (`[data-copied]`, styled in ui/index.html). One on a page, in the sidebar. -->
<script module>
  export const uses = [];
  const ERR = "[data-refused], [role=alert], [data-failure], [data-frame=failed]";
  const OWN = "button, a, input, select, textarea, summary, [role=button], [contenteditable]";
</script>

<script>
  import { bus } from "plexus-ui/host";
  const b = bus();
  // SURFACE-10: `sheet`, drawn on the sheet — an error as it stands once copied; no press is heard there.
  let { sheet = null } = $props();
  function said(el) {
    if (el.dataset.copy) return el.dataset.copy;
    if (el.dataset.frame === "failed") return el.dataset.failed ?? "";
    const c = el.cloneNode(true);
    c.querySelectorAll(OWN).forEach((x) => x.remove());
    return c.textContent.replace(/\s+/g, " ").trim();
  }
  function within(el) {
    for (let n = el.parentElement; n; n = n.parentElement) if (n.localName.includes("-") && n.localName !== "app-frame") return n.localName;
    return "";
  }
  async function put(text) {
    try { await navigator.clipboard.writeText(text); return true; } catch { /* the older way, below */ }
    const t = document.createElement("textarea");
    t.value = text; t.setAttribute("readonly", ""); t.style.position = "fixed"; t.style.opacity = "0";
    document.body.append(t); t.select();
    try { return document.execCommand("copy"); } catch { return false; } finally { t.remove(); }
  }
  $effect(() => {
    if (sheet) return;
    const click = async (e) => {
      const el = e.target.closest?.(ERR);
      if (!el || e.button || e.target.closest(OWN) || String(getSelection() ?? "").trim()) return;
      const text = said(el), comp = within(el);
      if (!text) return;
      const lines = [text, comp && "in: " + comp, "page: " + (location.hash || "#/"),
        "interface: " + (document.querySelector('meta[name="menger-ui-version"]')?.content.slice(0, 12) ?? ""), "at: " + new Date().toISOString()];
      if (!(await put(lines.filter(Boolean).join("\n")))) { b.emit("failure", { kind: "browser_refused", action: "copying" }); return; }
      el.dataset.copied = "";
      setTimeout(() => delete el.dataset.copied, 1600);
    };
    addEventListener("click", click);
    return () => removeEventListener("click", click);
  });
</script>

{#if sheet}<p class="copy-sample" data-refused data-copied>A write the server refused, just copied</p>{/if}

<style>
  .copy-sample { margin: 0; padding: 8px 10px; color: var(--warn); font-size: 13px; }
</style>
