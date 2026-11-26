<script module>
  export const uses = ["notes.slot","notes.watch"];
  const steps = ["Heard","Written","Compiled","Live"];
</script>
<script>
  import { live } from "plexus-ui/host";
  let { note } = $props();
  let expanded = $state(false);
  const model = live({snapshot:"notes.slot", params:()=>({id:note}), changes:"notes.watch",
    changes_params:()=>({id:note}), key:"id", on:{slot_changed:"upsert:slot",building_changed:"upsert:slot"}});
  const slot = $derived(model.rows.find(r=>r.id===note && Array.isArray(r.fills)));
  const build = $derived(slot?.building);
  const reached = $derived(build ? steps.findIndex(s=>s.toLowerCase()===build.step) : slot?.fill ? 3 : -1);
  const number = $derived(build ? (slot?.fills[0]?.n ?? 0)+1 : slot?.fill?.n);
  const status = $derived(build?.failed ? "Build failed" : build ? ["Starting","Heard","Written","Compiled"][reached+1] : slot?.fill ? "Live" : "Waiting");
  function stageState(i){
    if(build?.failed && i===reached+1)return "failed";
    if(i===reached && !build?.failed)return "current";
    return i<=reached ? "done" : "pending";
  }
</script>
{#if slot}
  <div class="progress">
    <button type="button" aria-expanded={expanded} aria-label={'Slot progress, '+status+'. '+(expanded?'Hide':'Show')+' details'} onclick={()=>expanded=!expanded}>
      <span>Slot</span>
      <span class="marks" aria-hidden="true">
        {#each steps as label,i}<i data-stage={label} data-state={stageState(i)}></i>{/each}
      </span>
      <span class="status" role="status">{status}{#if number} · v{number}{/if}</span>
      <span class="caret" aria-hidden="true">{expanded?'▴':'▾'}</span>
    </button>
    {#if expanded}
      <div class="detail">
        <ol aria-label="Slot build stages">{#each steps as label,i}<li><i data-state={stageState(i)}></i>{label}<span class="sr">{stageState(i)}</span></li>{/each}</ol>
        {#if build?.say || slot.fill?.say}<p>{build ? build.say ?? "" : slot.fill.say}</p>{/if}
      </div>
    {/if}
  </div>
{/if}
<style>
  .progress { color:var(--ws-dock-ink); font:11px/1.4 var(--sans); }
  button { appearance:none; border:0; background:none; display:flex; align-items:center; gap:9px; min-height:27px; padding:2px 7px; max-width:100%; font:inherit; color:inherit; cursor:pointer; border-radius:4px; }
  button:focus-visible, button:global([data-sheet~=focus]) { outline:2px solid var(--focus); outline-offset:-2px; }
  .marks { width:57px; display:grid; grid-template-columns:repeat(4,1fr); align-items:center; justify-items:center; }
  i { display:inline-block; box-sizing:border-box; width:5px; height:2px; border-radius:2px; background:currentColor; }
  i[data-state=pending] { opacity:.32; }
  i[data-state=done] { width:5px; height:5px; border:1px solid currentColor; border-radius:50%; background:none; }
  i[data-state=current] { width:8px; height:8px; border-radius:50%; background:var(--ws-dock-on); }
  i[data-state=failed] { width:7px; height:7px; border-radius:0; transform:rotate(45deg); background:var(--err-fg); }
  .status { font-variant-numeric:tabular-nums; } .caret { opacity:.7; }
  .detail { padding:4px 7px 7px; } ol { list-style:none; display:flex; gap:5px 13px; flex-wrap:wrap; margin:0; padding:0; }
  li { display:inline-flex; gap:4px; align-items:center; } p { margin:3px 0 0; }
  .sr { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); }
</style>
