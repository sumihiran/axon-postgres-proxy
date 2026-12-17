# axon-postgres-proxy-ui

The Axon Postgres Proxy web UI. It is a single-page app with no build step: the files in `assets/` are
compiled into the binary.

It runs two ways:

- **Embedded.** `axon_postgres_proxy_ui::assets()` is a router the Axon Postgres Proxy server mounts on its own HTTP
  port (the server's default `ui` feature). The dev image ships this way.
- **Standalone.** The `axon-postgres-proxy-ui` binary serves the app on its own port and forwards the
  app's API calls to an Axon Postgres Proxy node, so the UI can be deployed and scaled apart from the
  database nodes.

```bash
AXON_POSTGRES_PROXY_UI_UPSTREAM=http://localhost:9024 AXON_POSTGRES_PROXY_UI_PORT=8080 cargo run -p axon-postgres-proxy-ui
```

`AXON_POSTGRES_PROXY_UI_UPSTREAM` takes the nodes of a cluster as well, separated by commas. Every node
serves the same API over the same database, so the UI talks to one of them and turns to the
next when that one cannot be reached:

```bash
AXON_POSTGRES_PROXY_UI_UPSTREAM=http://localhost:9024,http://localhost:9025,http://localhost:9026 cargo run -p axon-postgres-proxy-ui
```

## Signing in

A node that requires a token refuses the UI's calls until the user presents one. With an
OIDC identity provider configured, the UI signs users in there, as Temporal's UI does: its
server runs the authorization code flow (with PKCE) at `/auth/sso`, takes the browser back at
`/auth/sso/callback`, and hands the provider's access token (or its ID token, with
`AXON_POSTGRES_PROXY_UI_AUTH_USE_ID_TOKEN_AS_BEARER=true`) to the app, which presents it to the node as a
bearer token. The node checks the token and its roles; the UI decides nothing about access.
When the node refuses a token that has expired, the app signs the user in again.

```bash
AXON_POSTGRES_PROXY_UI_AUTH_PROVIDER_URL=https://idp.example.com/realms/axon-postgres-proxy \
AXON_POSTGRES_PROXY_UI_AUTH_CLIENT_ID=axon-postgres-proxy-ui AXON_POSTGRES_PROXY_UI_AUTH_CLIENT_SECRET=... \
AXON_POSTGRES_PROXY_UI_AUTH_CALLBACK_URL=https://ui.example.com/auth/sso/callback \
cargo run -p axon-postgres-proxy-ui
```

The same variables configure the UI a server serves on its own HTTP port; the callback is
then that node's `/auth/sso/callback`. Without a provider, the app asks the user to type a
token where the node requires one: the shared admin token of a development setup.

The standalone server speaks TLS with `AXON_POSTGRES_PROXY_UI_TLS_CERT` and `AXON_POSTGRES_PROXY_UI_TLS_KEY`, reaches
`https` nodes trusting `AXON_POSTGRES_PROXY_UI_UPSTREAM_CA_CERT` (or the public authorities), and
presents `AXON_POSTGRES_PROXY_UI_UPSTREAM_CLIENT_CERT` and `AXON_POSTGRES_PROXY_UI_UPSTREAM_CLIENT_KEY` to nodes
that require a client certificate. See `src/main.rs` for every setting.
