# axon-postgres-proxy-server

The Axon Postgres Proxy server binary. It opens its database, then serves gRPC and HTTP until it is told to stop: PostgreSQL for a node of a deployment or a cluster (`axon-postgres-proxy`), or Turso in the process for a development server (`axon-postgres-proxy start-dev [--db-file PATH]`), which is one process and never part of a cluster.

Its configuration is the environment; `src/main.rs` lists every variable. Access control is open by default, by shared tokens (`AXON_POSTGRES_PROXY_ACCESS_TOKEN`, `AXON_POSTGRES_PROXY_ADMIN_TOKEN`) for development and tests, or by the roles in tokens of an OIDC identity provider (`AXON_POSTGRES_PROXY_AUTH_*`, `AXON_POSTGRES_PROXY_JWT_*`). TLS, mutual TLS, and TLS between the nodes are configured with `AXON_POSTGRES_PROXY_TLS_*`, and the web UI's sign-in with `AXON_POSTGRES_PROXY_UI_AUTH_*`.
