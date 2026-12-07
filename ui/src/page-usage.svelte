<!-- V2-31: a person's usage page — #/usage (yours), #/usage/:principal (an admin's look at another): quota-usage and the palette. SV-4: real Svelte (svelte/1), page-usage.rhx's port (ui/retired-rhx/).
     V2-68: the caller's quota schema says whether it may ask the whole system's table.
     V2-77: under the usage, open-uploads — the reader's open uploads (an admin's look: that principal's), each with a cancel where the caller may.
     V2-70: below the person's own, quota-history — their consumption over time (the system's is in quota-total). -->
<script module>
  export const uses = ["quota.schema", "media.schema", "members.mine"];
</script>

<script>
  import { quotaAccess } from "./quota-usage.svelte";
  import OpenUploads from "plexus-ui:open-uploads";
  import QuotaUsage from "plexus-ui:quota-usage";
  import QuotaTotal from "plexus-ui:quota-total";
  import QuotaHistory from "plexus-ui:quota-history";
  let { principal = null } = $props();

  const access = quotaAccess();
  const own = $derived(!principal || principal === access.principal);
  const mayReadUsage = $derived(own || access.maySet);
</script>

<section class="page page-usage">
  <header class="page-title"><h1>usage</h1></header>
  {#if access.table && access.maySet}<QuotaTotal/>{/if}
  {#if mayReadUsage}<QuotaUsage {principal}/>{/if}
  {#if own || access.admin}
    <OpenUploads principal={own ? null : principal} cancelable={access.mayCancel || null}/>
  {/if}
  {#if mayReadUsage}
    <QuotaHistory {principal}/>
  {:else if access.ready && !access.admin}
    <p class="page-title" data-refused="">Only an admin of everything can see someone else's usage.</p>
  {/if}
  <div data-slot="palette"></div>
</section>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  .page-usage { padding-bottom: 40px; min-height: 100vh; min-height: var(--page-height, calc(100dvh - var(--foot, 0px))); color: var(--ink); background: var(--bg); font-family: var(--font-text); font-size: var(--text-size); }
  .page-title { max-width: 980px; margin: 0 auto; padding: 16px 24px 0; }
  .page-title h1 { margin: 0; font-family: var(--font-display); font-size: 20px; font-weight: var(--weight-strong); color: var(--ink); }
</style>
