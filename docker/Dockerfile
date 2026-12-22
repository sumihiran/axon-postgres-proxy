# Builds two images from the repository root:
#
#   docker build -f docker/Dockerfile -t axon-postgres-proxy:dev .
#       a development server: `axon-postgres-proxy start-dev`, one process with its data in Turso, in
#       memory unless run with `--db-file /data/axon-postgres-proxy.db` and a volume on /data. For
#       development and for test harnesses that can start only one container; never part
#       of a cluster. This is the default target.
#
#   docker build -f docker/Dockerfile --target server -t axon-postgres-proxy:server .
#       Axon Postgres Proxy alone. It needs AXON_POSTGRES_PROXY_DATABASE_URL; run several against one PostgreSQL
#       to form a cluster (see docker/cluster/compose.yaml). Web UI included. This is the
#       image that is published; with the command `start-dev` it is a development server.
#
#   docker build -f docker/Dockerfile --target ui -t axon-postgres-proxy:ui .
#       the web UI alone. It forwards to the node named by AXON_POSTGRES_PROXY_UI_UPSTREAM.
#
# The images hold the C library, the certificate authorities, BusyBox, and the program, and no
# package manager. BusyBox gives them a shell and small tools, `wget` among them.
#
# Docker checks each container's health with the HEALTHCHECK below: a node is healthy if it serves,
# the web UI if its port answers. Kubernetes ignores HEALTHCHECK; probe `/health` from the pod's
# definition.
#
# They run as user 65532, so what is mounted into them must be readable by that user, and a
# database file goes on a volume at /data.

FROM rust:1.99-bookworm AS build
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p axon-postgres-proxy-server -p axon-postgres-proxy-ui \
    && cp target/release/axon-postgres-proxy target/release/axon-postgres-proxy-ui /usr/local/bin/ \
    # Debug information is most of the binary's size; backtraces still name functions without it.
    && strip --strip-debug /usr/local/bin/axon-postgres-proxy /usr/local/bin/axon-postgres-proxy-ui \
    && mkdir /data

# The debug variant is the same image with BusyBox in /busybox, which is on the PATH. Docker runs
# the command of a health check with /bin/sh, so the shell is there too.
FROM gcr.io/distroless/cc-debian13:debug-nonroot AS base
USER 0
RUN ["/busybox/ln", "-s", "/busybox/sh", "/bin/sh"]
USER 65532
COPY --from=build --chown=65532:65532 /data /data

FROM base AS server
COPY --from=build /usr/local/bin/axon-postgres-proxy /usr/local/bin/axon-postgres-proxy
COPY LICENSE NOTICE /usr/share/doc/axon-postgres-proxy/
EXPOSE 9024 8124 9124
# On the metrics port, which speaks plain HTTP even where the others speak TLS.
HEALTHCHECK --interval=30s --timeout=5s --retries=3 --start-period=60s --start-interval=1s \
    CMD wget -q -O /dev/null "http://127.0.0.1:${AXON_POSTGRES_PROXY_METRICS_PORT:-9124}/health" || exit 1
ENTRYPOINT ["axon-postgres-proxy"]

FROM base AS ui
COPY --from=build /usr/local/bin/axon-postgres-proxy-ui /usr/local/bin/axon-postgres-proxy-ui
COPY LICENSE NOTICE /usr/share/doc/axon-postgres-proxy/
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --retries=3 --start-period=60s --start-interval=1s \
    CMD nc -z 127.0.0.1 "${AXON_POSTGRES_PROXY_UI_PORT:-8080}" || exit 1
ENTRYPOINT ["axon-postgres-proxy-ui"]

FROM server AS dev
ENTRYPOINT ["axon-postgres-proxy", "start-dev"]
