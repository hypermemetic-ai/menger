# Menger browser sessions

A browser canvas item stores its placement and the type `browser`. Opening it starts
a fresh Firefox ESR profile on the machine running the worker. The same
`browser-session` component works on a sheet and on a canvas. Menger carries
the display, keyboard and pointer over its own WebSocket. Closing the session
discards the browser profile. The canvas remembers the item's placement.

## Single-user local Menger on Linux

This opt-in worker uses rootless Podman, Python 3.11 or later, and the existing
canvas browser viewer. It runs one session at a time with a 30-minute limit.
The local container shares the Linux kernel. Keep this worker on the
single-user installation whose operator chooses the accessible services.

From a checkout with the browser canvas component, prepare the worker and viewer:

```sh
podman build -t localhost/menger-browser:local -f browser/guest/Containerfile browser/guest
(cd browser/client && npm ci && npm run build)
```

Start the worker as your regular account. This example enables one dev server:

```sh
python3 browser/local_worker.py --socket "$XDG_RUNTIME_DIR/menger-browser/worker.sock" \
  --allow-local-port 3000
```

From the checkout in another terminal, start a local Menger that includes the
browser routes and canvas component. For a source build, run `scripts/embed-ui`
then `cargo build --locked --bin menger` first. Pass the viewer settings to
the server at startup:

```sh
MENGER_BROWSER_SOCKET="$XDG_RUNTIME_DIR/menger-browser/worker.sock" \
MENGER_BROWSER_VIEWER_JS="$PWD/browser/client/dist/viewer.js" \
MENGER_BROWSER_ORIGIN=http://127.0.0.1:4456 \
  target/debug/menger start
```

Open the same origin you configured. In a note canvas, choose **Browser → Add
element → Open browser**, then navigate to `http://127.0.0.1:3000`. **End
session** closes Firefox. Use Ctrl-C in the worker terminal to stop the worker.

The container has only loopback and starts with zero host or Internet destinations.
Each repeated `--allow-local-port PORT` forwards one TCP port to the Menger
machine's IPv4 loopback. Any page opened in that browser can attempt to use an
enabled port. Use a public-only configuration when browsing third-party pages.
Each `--allow-site example.org` forwards port 443 to that name's public IPv4
destination. The worker checks the DNS answers for each connection and connects
to the checked IP. Sites that use another host for assets or sign-in need that
host enabled separately. These controls operate at the TCP destination level.

## Firecracker worker

Use a Linux KVM host with the SUPERCONDUCTOR-48 version of
`plexus-sandboxes`, its Firecracker binary, kernel, and guest init. Give this worker
its own sandboxes service and an operator key admitted to that service. The worker
recovers its outstanding guests of the configured image on startup. The sandboxes
service must share its Firecracker socket directory with the worker.

From this directory, build the guest and the static viewer:

```sh
podman build -t localhost/menger-browser:1 -f guest/Containerfile guest
(cd client && npm ci && npm run build)
```

Start the worker under the account that owns the sandboxes runtime and has the
Synapse key. Choose the HTTPS destinations that guests may reach. An exact host
or wildcard suffix is accepted for each `--egress` flag. Guest VMs have no network
device. Their HTTPS connections use the sandboxes service's public-destination proxy.

```sh
python3 worker.py --socket "$XDG_RUNTIME_DIR/menger-browser/worker.sock" \
  --sandboxes-runtime "$XDG_RUNTIME_DIR/sandboxes" \
  --service ws://127.0.0.1:4790/ws --agent browser-worker \
  --image localhost/menger-browser:1 --egress example.org
```

For the Menger server, set `MENGER_BROWSER_SOCKET` to the private worker socket,
`MENGER_BROWSER_VIEWER_JS` to the generated `client/dist/viewer.js`, and
`MENGER_BROWSER_ORIGIN` to the exact public origin clients visit. A remote KVM
host can supply the socket over a private Unix-socket tunnel. A containerized Menger
needs read access to the viewer and permission to connect to that socket. The
worker accepts the Menger service account through filesystem permissions. Keep
the socket private. The browser and guest tooling stay outside Menger's Rust build.
