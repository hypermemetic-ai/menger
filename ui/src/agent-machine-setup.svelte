<script module>
  export const uses = [];
</script>

<script>
  import CodeCard from "./code-card.svelte";

  const agents = "https://agents-test.menger.sh";
  const pairPage = agents + "/#/pair";
  const signIn = agents + "/login?next=" + encodeURIComponent("/#/pair");
  let machine = $state("laptop");
  let terminalLink = $state("");

  const validName = $derived(/^[a-z][a-z0-9_]{0,63}$/.test(machine)
    && !["placements", "schema", "list", "watch", "offer"].includes(machine));
  const command = $derived(`plexus-agents host \\\n  --server wss://agents-test.menger.sh/ws \\\n  --app ${agents} \\\n  --name ${machine} \\\n  --root "$PWD" \\\n  --db ~/.plexus/agents-${machine}.db`);

  // A terminal link opens a pending request. The signed-in owner confirms it on the Agents origin.
  const pairingLink = $derived.by(() => {
    try {
      const url = new URL(terminalLink.trim());
      if (url.origin === agents && /^#\/pair\/[a-z0-9-]+$/i.test(url.hash)) return agents + "/" + url.hash;
    } catch { /* still typing */ }
    return "";
  });
</script>

<section aria-labelledby="machine-setup" class="setup">
  <h2 id="machine-setup">Connect a machine to your account</h2>
  <p>Claude runs on your computer. Sign in to Menger Agents with the account that should own the machine and its threads.</p>
  <p>Give your local agent the <a href="https://menger.sh/guide/connect-an-agent.md" target="_blank" rel="noopener noreferrer">installation and pairing instructions</a>. It can also find this public document in <a href="https://menger.sh/llms.txt" target="_blank" rel="noopener noreferrer">menger.sh/llms.txt</a>. You confirm the code when the host is ready.</p>
  <a href={signIn} target="_blank" rel="noopener noreferrer">Sign in to Menger Agents</a>
  <ol>
    <li>
      <h3>Run the host on your computer</h3>
      <p>Open a terminal in the project folder you want to use for threads on this machine.</p>
      <label>Machine name <input bind:value={machine} spellcheck="false" autocomplete="off" /></label>
      {#if validName}
        <CodeCard code={command} info="sh" />
      {:else}
        <p role="status">Choose a name like <code>laptop</code> or <code>work_mac</code>. Start with a lowercase letter and use up to 64 lowercase letters, digits or underscores. Reserved service names cannot be used.</p>
      {/if}
      <p>Leave the command running. It prints a pairing link and a short code.</p>
    </li>
    <li>
      <h3>Confirm the pairing code</h3>
      <label>Pairing link from your terminal
        <input type="url" bind:value={terminalLink} placeholder="https://agents-test.menger.sh/#/pair/…" spellcheck="false" autocomplete="off" />
      </label>
      {#if terminalLink.trim() && !pairingLink}<p role="status">Paste the full pairing link printed by the host, or use the short code below.</p>{/if}
      <div class="links">
        {#if pairingLink}<a href={pairingLink} target="_blank" rel="noopener noreferrer">Review this machine</a>{/if}
        <a href={pairPage} target="_blank" rel="noopener noreferrer">Enter a short code in Menger Agents</a>
      </div>
      <p>Check that the machine name and code match your terminal, then choose <strong>Pair</strong>.</p>
    </li>
    <li>
      <h3>Start a thread</h3>
      <p>Once paired, choose a folder on that machine and send your first prompt.</p>
      {#if validName}<a href={agents + "/#/h/" + encodeURIComponent(machine) + "/new"} target="_blank" rel="noopener noreferrer">Start a thread on {machine}</a>{/if}
    </li>
  </ol>
</section>

<style>
  .setup { padding: 1rem; margin: 1rem 0 1.5rem; border: var(--border) solid var(--line); border-radius: var(--radius); }
  h2, h3 { margin: 0; }
  h3 { font-size: 1rem; }
  p { margin: .4rem 0; }
  ol { margin: .9rem 0 0; padding-left: 1.6rem; }
  li { padding: .5rem 0 .65rem .2rem; }
  li + li { border-top: var(--border) solid var(--line); }
  label { display: grid; gap: .3rem; margin: .6rem 0; }
  input { box-sizing: border-box; width: 100%; }
  .links { display: flex; flex-wrap: wrap; gap: .5rem 1rem; }
  a { color: var(--accent); overflow-wrap: anywhere; }
</style>
