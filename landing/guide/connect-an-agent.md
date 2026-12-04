# Connect this machine to Menger Agents

To offer a local agent in Menger, use Axon on the agent machine and open the [Agents page on Menger test](https://app-test.menger.sh/app/#/agent) as the same Menger principal.

Use an Axon build with signed subscription support. Source revision `1302bf80a101001f2a237e08844b929f15c2cb32` supports this flow. The public signed 0.1.0 release predates it. If you need a compatible build or a key for the browser identity, report that prerequisite to the owner before continuing.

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

Keep Axon running. On the [Agents page](https://app-test.menger.sh/app/#/agent), select **Refresh** and choose **laptop**. If the page supports duplex connections, select **Connect** and send a prompt. A reply verifies the full path. If the host and the browser use different principals, the browser will not list the host. Keep the key file on the device.
