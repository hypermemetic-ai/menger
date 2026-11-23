# Connect this machine to Menger Agents

If the owner asks you to connect their machine to Menger Agents, run the host on the computer where Claude and the project files live. The owner confirms the pairing in their browser. The current pairing service is https://agents-test.menger.sh/.

## 1. Install the commands

Check what is already available in the account that will run the host.

```sh
command -v plexus-agents
command -v claude
```

If Claude is missing, install Claude Code for your platform using [Anthropic's setup instructions](https://code.claude.com/docs/en/setup). Run `claude --version` and `claude auth status`. If sign-in is required, have the owner complete `claude auth login` on this machine.

If you already have `plexus-agents`, continue to step 2. For a source install on Linux, use Rust 1.97, Cargo, a native C build toolchain and three sibling source directories. The host's [build manifest](https://github.com/hypermemetic-ai/plexus-agents/blob/55e6cf9a856f7f979e0830651af53a2d98be7912/deploy/Dockerfile) pins its dependencies. Use these checkouts in the same parent directory:

| Directory | Git revision |
| --- | --- |
| [plexus-agents](https://github.com/hypermemetic-ai/plexus-agents) | `55e6cf9a856f7f979e0830651af53a2d98be7912` |
| plexus-harness | `7f42216f8aa1868fc2969563d72b9fe9e36855a4` |
| [plexus-login](https://github.com/hypermemetic-ai/plexus-login) | `05a0efe575471e2506e497ff9b4abd3a03b40fef` |

The harness dependency currently requires a maintainer-provided checkout. On a clean machine without it, ask the maintainer for that revision or a supported host binary for this OS and architecture. Resume once you have it. With the three checkouts in place, run from their parent:

```sh
cargo install --locked --path ./plexus-agents --root "$HOME/.local"
export PATH="$HOME/.local/bin:$PATH"
command -v plexus-agents
```

## 2. Start the host

Choose a short machine name, such as `laptop`. From the project directory the owner wants to use, start the host in a terminal that will stay open. With a terminal multiplexer, use a dedicated session you can return to.

```sh
machine=laptop
mkdir -p "$HOME/.plexus"
plexus-agents host \
  --server wss://agents-test.menger.sh/ws \
  --app https://agents-test.menger.sh \
  --name "$machine" \
  --root "$PWD" \
  --db "$HOME/.plexus/agents-$machine.db"
```

The first run prints a pairing link and a short code. Send those to the owner in your current private conversation. Leave the host running while they confirm.

## 3. Have the owner confirm and verify

Ask the owner to open the printed link, sign in with the account that should own this machine, compare the machine name and code with your message, and select **Pair**. They can also enter the code at https://agents-test.menger.sh/#/pair.

Open https://agents-test.menger.sh/#/h/laptop/new (replace `laptop` with the chosen name), select the project folder, and send a short prompt. A reply in that thread verifies the connection through to the local Claude process. To reconnect later, start the same host command under the same OS account with its existing key and database.

## If the owner means the chat inside Menger

The ACP chat at https://app-test.menger.sh/app/#/agent uses Axon and an ACP adapter. A host paired above appears in Menger Agents. For the in-app chat, use an Axon build with signed subscription support (source revision `1302bf80a101001f2a237e08844b929f15c2cb32` supports it). The signed public Axon 0.1.0 release predates this feature. If a compatible binary is unavailable, report that prerequisite.

With Node.js and npm, install the Claude ACP adapter under the local user account:

```sh
npm install --global --prefix "$HOME/.local" @agentclientprotocol/claude-agent-acp
export PATH="$HOME/.local/bin:$PATH"
command -v claude-agent-acp
```

Use the local key file for the same Menger principal that will open the chat. The principal needs the agent methods on its organization, for example through the `agent_user` role. Set `KEY_FILE` to the existing path on this machine, then run:

```sh
axon --key-file "${KEY_FILE:?set KEY_FILE to your Menger identity file}" \
  --url wss://app-test.menger.sh/ws menger agent attach --name laptop -- claude-agent-acp
```

Keep Axon running. In the Menger chat select **Refresh**, choose **laptop**, connect, and send a prompt. If the host and the browser use different principals, the browser will not list the host. Keep the key file on the device.
