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

FROM rust:1.99-bookworm AS build
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p axon-postgres-proxy-server -p axon-postgres-proxy-ui \
    && cp target/release/axon-postgres-proxy target/release/axon-postgres-proxy-ui /usr/local/bin/ \
    # Debug information is most of the binary's size; backtraces still name functions without it.
    && strip --strip-debug /usr/local/bin/axon-postgres-proxy /usr/local/bin/axon-postgres-proxy-ui

FROM debian:bookworm-slim AS server
COPY --from=build /usr/local/bin/axon-postgres-proxy /usr/local/bin/axon-postgres-proxy
COPY LICENSE NOTICE /usr/share/doc/axon-postgres-proxy/
EXPOSE 9024 8124 9124
ENTRYPOINT ["axon-postgres-proxy"]

FROM debian:bookworm-slim AS ui
COPY --from=build /usr/local/bin/axon-postgres-proxy-ui /usr/local/bin/axon-postgres-proxy-ui
COPY LICENSE NOTICE /usr/share/doc/axon-postgres-proxy/
EXPOSE 8080
ENTRYPOINT ["axon-postgres-proxy-ui"]

FROM debian:bookworm-slim AS dev
COPY --from=build /usr/local/bin/axon-postgres-proxy /usr/local/bin/axon-postgres-proxy
COPY LICENSE NOTICE /usr/share/doc/axon-postgres-proxy/
RUN mkdir /data
EXPOSE 9024 8124 9124
ENTRYPOINT ["axon-postgres-proxy", "start-dev"]
