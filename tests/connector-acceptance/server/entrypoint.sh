#!/bin/sh
# Starts PostgreSQL inside the container, waits for it, and then runs the proxy on it, with
# the ports and the settings the connector's test fixture gives a server (AXONIQ_AXONSERVER_*).
set -eu

export POSTGRES_USER=proxy POSTGRES_PASSWORD=proxy POSTGRES_DB=events
docker-entrypoint.sh postgres -c listen_addresses=127.0.0.1 >/var/log/postgres.log 2>&1 &
until pg_isready -h 127.0.0.1 -U proxy -d events -q; do sleep 0.2; done

export AXON_POSTGRES_PROXY_DATABASE_URL="postgres://proxy:proxy@127.0.0.1:5432/events"
export AXON_POSTGRES_PROXY_HTTP_PORT=8024
export AXON_POSTGRES_PROXY_GRPC_PORT=8124
export AXON_POSTGRES_PROXY_NODE_NAME="${AXONIQ_AXONSERVER_NAME:-axonserver}"
export AXON_POSTGRES_PROXY_HOST_NAME="${AXONIQ_AXONSERVER_HOSTNAME:-localhost}"
export AXON_POSTGRES_PROXY_LOG_LEVEL="${AXON_POSTGRES_PROXY_LOG_LEVEL:-info}"

access="$(echo "${AXONIQ_AXONSERVER_ACCESSCONTROL_ENABLED:-false}" | tr '[:upper:]' '[:lower:]')"
if [ "$access" = "true" ]; then
  export AXON_POSTGRES_PROXY_ACCESS_TOKEN="${AXONIQ_AXONSERVER_ACCESSCONTROL_TOKEN:?}"
  export AXON_POSTGRES_PROXY_ADMIN_TOKEN="${AXONIQ_AXONSERVER_ACCESSCONTROL_ADMIN_TOKEN:-$AXON_POSTGRES_PROXY_ACCESS_TOKEN}"
fi

exec axon-postgres-proxy
