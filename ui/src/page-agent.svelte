<script module>
  export const uses = ["agent.available", "agent.connect"];
</script>

<script>
  import { onMount, tick } from "svelte";
  import { bus } from "plexus-ui/host";
  import CodeCard from "./code-card.svelte";
  import SearchSelect from "./search-select.svelte";

  const b = bus();
  const socket = new URL("/ws", location.origin);
  socket.protocol = location.protocol === "https:" ? "wss:" : "ws:";
  const attachCommand = `axon --key-file "$KEY_FILE" --url "${socket.href}" menger agent attach --name laptop -- claude-agent-acp`;
  const duplexAvailable = typeof b.duplex === "function";
  let names = $state([]);
  let name = $state("");
  let cwd = $state("/");
  let resume = $state("");
  let session = $state("");
  let phase = $state("offline");
  let loading = $state(false);
  let notice = $state("");
  let draft = $state("");
  let messages = $state([]);
  let permission = $state(null);
  let transcript;
  let wire;
  let nextId = 0;
  let generation = 0;
  let mounted = false;
  const pending = new Map();

  async function refresh() {
    loading = true;
    notice = "";
    try {
      const result = await b.call("agent.available", {});
      if (!mounted) return;
      if (!result.ok) throw new Error(result.message || "Agent access was refused.");
      names = result.events.filter(n => typeof n === "string");
      if (!names.includes(name)) name = names[0] ?? "";
    } catch (e) {
      if (mounted) { names = []; name = ""; notice = e.message; }
    } finally {
      if (mounted) loading = false;
    }
  }

  function close(reason = "") {
    generation++;
    const previous = wire;
    wire = null;
    phase = "offline";
    permission = null;
    previous?.stop();
    for (const { reject } of pending.values()) reject(new Error(reason || "Disconnected"));
    pending.clear();
    notice = reason;
  }

  function frame(packet) {
    if (!wire) throw new Error("Disconnected");
    return wire.send({ json: JSON.stringify({ jsonrpc: "2.0", ...packet }) });
  }

  function request(method, params) {
    const id = ++nextId;
    return new Promise((resolve, reject) => {
      pending.set(id, { resolve, reject });
      try {
        Promise.resolve(frame({ id, method, params })).catch(e => {
          if (pending.delete(id)) reject(e);
        });
      } catch (e) { pending.delete(id); reject(e); }
    });
  }

  function append(speaker, text, chunk = false) {
    const follow = !transcript || transcript.scrollHeight - transcript.scrollTop - transcript.clientHeight < 60;
    const last = messages.at(-1);
    if (chunk && last?.speaker === speaker) last.text += text;
    else messages.push({ speaker, text });
    if (follow) tick().then(() => { if (transcript) transcript.scrollTop = transcript.scrollHeight; });
  }

  function receive(event) {
    if (event.type !== "data") { close(event.message ?? "Agent disconnected."); return; }
    let p;
    try { p = JSON.parse(event.content.json); }
    catch { close("The agent sent an unreadable ACP message."); return; }
    if (!p.method) {
      const waiting = pending.get(p.id);
      if (!waiting) return;
      pending.delete(p.id);
      if (p.error) waiting.reject(new Error(p.error.message || "Agent request failed."));
      else waiting.resolve(p.result);
      return;
    }
    if (p.method === "session/update") {
      if (session && p.params?.sessionId !== session) return;
      const u = p.params?.update;
      if (u?.sessionUpdate === "agent_message_chunk" && u.content?.type === "text") append("Agent", u.content.text, true);
      else if (u?.sessionUpdate === "user_message_chunk" && u.content?.type === "text") append("You", u.content.text, true);
      else if (u?.sessionUpdate === "tool_call") append("Tool", u.title ?? u.kind ?? "Tool call");
    } else if (p.id != null) {
      if (p.method === "session/request_permission" && p.params?.sessionId === session && !permission) {
        permission = { id: p.id, title: p.params.toolCall?.title ?? "Tool request", options: p.params.options ?? [] };
      } else {
        const answer = p.method === "session/request_permission" ? { result: { outcome: { outcome: "cancelled" } } }
          : { error: { code: -32601, message: "Unsupported client method" } };
        Promise.resolve(frame({ id: p.id, ...answer })).catch(e => close(e.message));
      }
    }
  }

  async function connect() {
    if (phase !== "offline" || !name) return;
    if (!duplexAvailable) { notice = "This Plexus UI host does not support sending agent messages yet."; return; }
    const current = ++generation;
    phase = "connecting";
    notice = "";
    session = "";
    messages = [];
    try {
      wire = b.duplex("agent.connect", { name }, event => { if (current === generation) receive(event); });
      const init = await request("initialize", { protocolVersion: 1, clientCapabilities: {}, clientInfo: { name: "menger", version: "1" } });
      if (current !== generation) return;
      if (init?.protocolVersion !== 1) throw new Error("The agent requires another ACP version.");
      const params = { cwd: cwd.trim(), mcpServers: [] };
      const id = resume.trim();
      if (id) {
        if (!init.agentCapabilities?.loadSession) throw new Error("This agent cannot resume a session by ID.");
        session = id;
        await request("session/load", { ...params, sessionId: id });
      } else {
        const opened = await request("session/new", params);
        if (current !== generation) return;
        if (!opened?.sessionId) throw new Error("The agent returned no session ID.");
        session = opened.sessionId;
      }
      if (current === generation) phase = "ready";
    } catch (e) { if (current === generation) close(e.message); }
  }

  async function send() {
    const text = draft.trim();
    if (!text || phase !== "ready") return;
    const current = generation;
    phase = "replying";
    notice = "";
    draft = "";
    append("You", text);
    try {
      const result = await request("session/prompt", { sessionId: session, prompt: [{ type: "text", text }] });
      if (current === generation && result?.stopReason === "cancelled") notice = "Reply stopped.";
    } catch (e) { if (current === generation) notice = e.message; }
    finally { if (current === generation) phase = "ready"; }
  }

  async function stop() {
    try { await frame({ method: "session/cancel", params: { sessionId: session } }); }
    catch (e) { close(e.message); }
  }

  async function decide(optionId) {
    if (!permission) return;
    const id = permission.id;
    permission = null;
    const outcome = optionId == null ? { outcome: "cancelled" } : { outcome: "selected", optionId };
    try { await frame({ id, result: { outcome } }); }
    catch (e) { close(e.message); }
  }

  onMount(() => {
    mounted = true;
    refresh();
    return () => { mounted = false; close(); };
  });
</script>

<section class="page-agent">
  <div data-slot="top" data-here="agent"></div>
  <main>
    <h1>Agents</h1>
    <header><h2>Agent chat</h2><span role="status">{phase === "offline" ? "Disconnected" : phase === "connecting" ? "Connecting…" : phase === "replying" ? "Replying…" : "Connected"}</span></header>
    <p>This chat lists ACP agents attached with your Menger identity.</p>
    {#if phase === "offline"}
      <p>To attach an agent here, set <code>KEY_FILE</code> to the local key file for your Menger identity, run this on the agent computer, then select <strong>Refresh</strong>. <a href="https://menger.sh/guide/connect-an-agent.md">Axon setup instructions</a></p>
      <CodeCard code={attachCommand} info="sh" />
      <div class="controls">
        <SearchSelect label="Attached agent" options={names} bind:value={name} disabled={!names.length || loading} />
        <button onclick={refresh} disabled={loading}>{loading ? "Looking…" : "Refresh"}</button>
        <button onclick={connect} disabled={!duplexAvailable || !name || loading || !cwd.trim().startsWith("/")}>Connect</button>
      </div>
      {#if !loading && !names.length && !notice}<p>No agents are attached to your Menger account.</p>{/if}
      {#if !duplexAvailable}<p>The installed Plexus UI host can list agents. Sending messages requires duplex support.</p>{/if}
      <details><summary>Session settings</summary>
        <label>Working directory on the agent host<input bind:value={cwd} /></label>
        <label>Resume session ID<input placeholder="Leave empty for a new conversation" bind:value={resume} /></label>
      </details>
    {:else}
      <div class="controls"><strong>{name}</strong><button onclick={() => close()}>Disconnect</button></div>
      {#if session}<details><summary>Session ID</summary><code>{session}</code></details>{/if}
    {/if}
    {#if notice}<p role="status">{notice}</p>{/if}
    <div class="transcript" role="log" aria-label="Conversation" bind:this={transcript}>
      {#each messages as message}<article><strong>{message.speaker}</strong><p>{message.text}</p></article>{/each}
    </div>
    {#if permission}
      <fieldset><legend>{permission.title}</legend>
        {#each permission.options as option}<button onclick={() => decide(option.optionId)}>{option.name}</button>{/each}
        <button onclick={() => decide(null)}>Cancel request</button>
      </fieldset>
    {/if}
    <form onsubmit={e => { e.preventDefault(); send(); }}>
      <label>Message<textarea bind:value={draft} rows="3" disabled={phase === "offline" || phase === "connecting"}></textarea></label>
      {#if phase === "replying"}<button type="button" onclick={stop}>Stop reply</button>
      {:else}<button disabled={phase !== "ready" || !draft.trim()}>Send</button>{/if}
    </form>
  </main>
  <div data-slot="palette"></div>
</section>

<span style="display:contents" data-slot="agent-follow" data-component="agent-follow"></span>

<style>
  .page-agent { min-height: 100dvh; color: var(--ink); background: var(--bg); font-family: var(--font-text); }
  main { margin: 1rem auto; padding: 0 1rem; max-width: 48rem; }
  header, .controls { display: flex; align-items: center; flex-wrap: wrap; gap: .75rem; }
  header { justify-content: space-between; }
  header span, summary { color: var(--muted); }
  details, form, fieldset { margin-top: 1rem; }
  label { display: grid; gap: .3rem; margin: .5rem 0; }
  input, textarea { box-sizing: border-box; width: 100%; }
  textarea { resize: vertical; }
  .transcript { max-height: 50dvh; overflow: auto; margin-top: 1rem; }
  article { padding: .75rem 0; border-top: var(--border) solid var(--line); }
  article p { white-space: pre-wrap; overflow-wrap: anywhere; margin: .3rem 0 0; }
</style>
