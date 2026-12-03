# RUN-10: menger as an image — a TESTED release's own bytes on a slim runtime,
# never a build from a checkout. `deploy/pipeline image [RELEASE]` stages the
# release's bin/menger, bin/run-menger, app/ and RELEASE into a scratch
# context beside this file and builds it (deploy/README.md "The image"):
#
#   context/release/bin/menger       the binary test ran
#   context/release/bin/run-menger   the release's own launcher (ports from the env)
#   context/release/app/             the Leptos app's build, served by --app-dist (empty on v2)
#   context/release/dist/            V2-7: the UI's bundle (ui.tar) and, once UI-5 lands, the
#                                    compiler module (ui-compiler.wasm) — empty before v2;
#                                    run-menger passes --ui-db-path, --ui-signer (each key of
#                                    MENGER_UI_SIGNERS) and --ui-compiler when they are there
#   context/release/RELEASE          commit, branch, steps, gate results
#
# The diagrams service (menger-diagrams + its Node program) is not in it:
# menger never calls it (README "Diagrams"), and it runs mermaid in a Node
# `vm`, which is no sandbox — it stays a local checker (decided in RUN-10).
#
# Inside the container menger binds 0.0.0.0 (RUN-8's --bind), the WebSocket on
# 8080 and the shell on 8081, the database in the /data volume; the REST
# bridge is off (it carries no identity). Every name it is reached by is an
# --allowed-host (MENGER_ALLOWED_HOSTS), or --public-url's (MENGER_PUBLIC_URL),
# as ACCESS-25 requires: 0.0.0.0 adds no name. ACCESS-24: menger has no open
# mode — a container started without MENGER_AUTH_PROVIDERS (or
# MENGER_IDENTITY) exits at once, saying so; the run supplies them.
# DEPLOY-51: trixie (glibc 2.41). The release binary is built on this machine
# and, since DIST-14, references GLIBC_2.39 (std's pidfd_spawnp), so bookworm's
# 2.36 can't load it. The base must be at least as new as the glibc it links.
FROM debian:trixie-slim
# ca-certificates: login providers' keys are fetched over https.
# chromium-headless-shell: draws the picture of a public note's slot (NOTES-22), one at a time, with no
# sign-in, no environment and no way out but this server. A container gives its own sandbox no user
# namespace, hence MENGER_PREVIEW_NO_SANDBOX: what it draws is what an editor of `*` authored.
# tini: PID 1 that hands SIGTERM to menger, which ends at once and cleanly on
# it (DIST-29), so `docker stop` stops it at once. menger runs as
# `menger start --foreground` (run-menger; MENGER_FOREGROUND below says the
# same): the server is tini's child itself, never a detached one.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates tini chromium-headless-shell fonts-dejavu-core \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --user-group --home-dir /data --shell /usr/sbin/nologin menger \
 && mkdir -p /data && chown menger:menger /data && chmod 0700 /data
COPY --chmod=0555 release/bin/menger release/bin/run-menger /opt/menger/bin/
COPY --chmod=0444 release/RELEASE /opt/menger/RELEASE
COPY release/app /opt/menger/app
COPY release/dist /opt/menger/dist
USER menger
WORKDIR /data
VOLUME /data
ENV MENGER_BIND=0.0.0.0 \
    MENGER_WS_PORT=8080 \
    MENGER_SHELL_PORT=8081 \
    MENGER_REST_PORT=8082 \
    MENGER_NO_REST=1 \
    MENGER_DB_PATH=/data/tickets.db \
    PLEXUS_NO_REGISTRY=1 \
    MENGER_FOREGROUND=1 \
    MENGER_PREVIEW_BROWSER=/usr/bin/chromium-headless-shell \
    MENGER_PREVIEW_NO_SANDBOX=1 \
    RUST_LOG=info
EXPOSE 8080 8081
ARG MENGER_RELEASE=unknown
ARG MENGER_COMMIT=unknown
LABEL org.opencontainers.image.title="menger" \
      org.opencontainers.image.source="https://github.com/hypermemetic-ai/menger" \
      org.opencontainers.image.revision="${MENGER_COMMIT}" \
      org.opencontainers.image.version="${MENGER_RELEASE}" \
      sh.menger.release="${MENGER_RELEASE}"
ENTRYPOINT ["/usr/bin/tini", "--", "/opt/menger/bin/run-menger"]
