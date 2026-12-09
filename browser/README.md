# Menger browser sessions

A browser canvas item stores its placement and the type `browser`. Opening it starts
Firefox ESR in a fresh Firecracker guest through a dedicated Plexus sandboxes service.
The same `browser-session` component can be placed on a component sheet or in a canvas.
The user's authenticated Menger WebSocket carries the noVNC framebuffer and input.
Closing or unloading the session destroys its VM. Returning to the canvas restores the
placement and offers a fresh browser. The default limits are one active session per
principal, three sessions per worker, and 30 minutes per session.

## Enable on a local Linux installation

The `canvas-browser` Cargo feature is off by default. From a source checkout
with the canvas UI, build the optional routes and the server:

```sh
scripts/embed-ui
cargo build --locked --bin menger --features canvas-browser
```

Run Menger and the Firecracker worker on the same KVM-capable Linux host.
The worker and Menger communicate over a private Unix socket. Layers-1 peering
is unnecessary for this configuration.

## Run a worker

Use a Linux KVM host with the SUPERCONDUCTOR-48 version of
`plexus-sandboxes`, its Firecracker binary, kernel, and guest init. Give this worker
its own sandboxes service and an operator key admitted to that service. The worker
recovers its outstanding guests of the configured image on startup. The sandboxes
service must share its Firecracker socket directory with the worker.

From the `browser/` directory, build the guest and the static viewer:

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

For the default local app address, run the following from the repository root
after starting the worker:

```sh
MENGER_BROWSER_SOCKET="$XDG_RUNTIME_DIR/menger-browser/worker.sock" \
MENGER_BROWSER_VIEWER_JS="$PWD/browser/client/dist/viewer.js" \
MENGER_BROWSER_ORIGIN=http://127.0.0.1:4456 \
  target/debug/menger start
```

Open that origin and choose **Browser in browser → Add element → Open browser** in a note
canvas. In Firefox, `localhost` refers to the guest. The standard worker forwards
only configured public HTTPS destinations.

## Choosing a canvas browser

Both components are available in the component sheet. On a `canvas-browser`
build, **Iframe browser** accepts an HTTPS address in the canvas picker. Adding
the item saves the address. Pressing **Open** contacts the destination from the
visitor's device. Reloading the note restores the address with the frame closed.
The external page gets a sandboxed frame with scripts and forms, an opaque
origin, and no referrer. Sites may refuse framing or require storage or sign-in
features unavailable in this sandbox. **New tab** opens the entered address
directly. The address field represents the URL the reader supplied. The parent
cannot read subsequent cross-origin navigation. A dedicated embed document
keeps the app shell's frame policy intact.

**Browser in browser** opens interactive Firefox through the configured
Firecracker worker. A closed item uses no guest. On touch devices,
**Keyboard** lets the user compose text with the device keyboard and send it to
the focused field in Firefox. **Enter** sends the Enter key into the guest.
Existing Browser items use the same component. Ending a session discards the
guest profile.
