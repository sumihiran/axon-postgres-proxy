# Axon Postgres Proxy

An event-sourcing server for applications that use the Axon Server client, with PostgreSQL as the
data store. Your application connects to it as it would to Axon Server, and the events end up in
PostgreSQL.

It serves:

- the event store
- DCB
- snapshots
- persistent streams
- event processor administration

> [!IMPORTANT]
> Commands and queries are out of scope. The proxy handles events only.

The proxy can run as a cluster of nodes that share one PostgreSQL database. Clustering is
experimental.

> [!WARNING]
> This is an alpha. A new version may need an empty database, so don't keep events in it that you
> can't lose.

## Quick start

You need Docker. The image runs on Intel and ARM.

Start a development server. It needs no PostgreSQL, and its data is gone when it stops:

```bash
docker run -d --name axon-postgres-proxy -p 127.0.0.1:8124:8124 -p 127.0.0.1:9024:9024 \
  ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.1 start-dev
```

Or start the proxy on PostgreSQL, which is how to run it for anything else:

```bash
docker network create axon
docker run -d --name axon-db --network axon \
  -e POSTGRES_USER=axon -e POSTGRES_PASSWORD=axon -e POSTGRES_DB=events postgres:18.7
docker run -d --name axon-postgres-proxy --network axon --restart on-failure \
  -p 127.0.0.1:8124:8124 -p 127.0.0.1:9024:9024 \
  -e AXON_POSTGRES_PROXY_DATABASE_URL=postgres://axon:axon@axon-db:5432/events \
  ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.1
```

Either way, create the `default` context once the server is up:

```bash
curl -X POST --retry 10 --retry-all-errors http://localhost:9024/v1/context/init
```

| Port | Serves |
| --- | --- |
| 8124 | Applications (gRPC) |
| 9024 | Web UI, HTTP API, `/health` |
| 9124 | Prometheus metrics |

Connections to PostgreSQL are encrypted whenever the database offers TLS. To verify the database's
certificate as well, mount its authority into the container and end the URL with
`?sslmode=verify-full&sslrootcert=/path/to/ca.pem`. The container runs as user 65532, which must
be able to read the file.

Open <http://localhost:9024> to see the contexts and their events. Every setting is listed at the
top of [`main.rs`](crates/axon-postgres-proxy-server/src/main.rs).

### Connecting an Axon Framework application

Tried with Axon Framework 5.0.5 and its `axon-server-connector` module. That module sends commands
and queries through the server unless told otherwise, and the proxy doesn't handle them. Keep both
in your application by turning two defaults off:

```java
var server = new AxonServerConfiguration();
server.setServers("localhost:8124");

EventSourcingConfigurer.create()
    .componentRegistry(registry -> registry
        .registerComponent(AxonServerConfiguration.class, config -> server)
        .disableEnhancer("org.axonframework.messaging.commandhandling.distributed.DistributedCommandBusConfigurationEnhancer")
        .disableEnhancer("org.axonframework.messaging.queryhandling.distributed.DistributedQueryBusConfigurationEnhancer"));
```

Without them, the first command fails with `UNIMPLEMENTED`.

## Limits

- **Upgrades**: none between alphas
- **Commands, queries, and event scheduling**: not supported
- **Contexts**: DCB only
- **Access**: open to anyone who can reach the ports, until you configure tokens and TLS
- **Clustering**: experimental
- **PostgreSQL**: tested on 18.7 only

## Performance

One node of the proxy and its PostgreSQL, with 2 CPUs and 2 GB each, on an AWS `c6id.4xlarge`
(the `baseline` profile, median of 3 runs, no errors):

| | Median | p99 |
| --- | ---: | ---: |
| Appends/s, 1 writer | 715 | 1.53 ms |
| Appends/s, 64 writers | 27,782 | 3.44 ms |
| Events/s, batches of 100 | 101,947 | 21.98 ms per batch |
| Catch-up events/s, 4 subscribers | 435,200 | 13.28 ms per 1,000 |
| Live delivery at 2,000 events/s | — | 0.88 ms |

These figures make appends look slower than they are. The load generator of the time added a
millisecond or more to most operations. That is fixed, and new figures will replace these.

The [report](perf/reports/2026-12-17-baseline-postgres.md) gives the setup, every scenario, and
what could skew the figures. The performance tests, and how to run them, are in
[`perf/README.md`](perf/README.md).

## Tests

[`tests/README.md`](tests/README.md) covers the Rust tests, and
[`tests/connector-acceptance/README.md`](tests/connector-acceptance/README.md) covers the Java
connector's own tests, which run against the proxy.

## Acknowledgements

Two open-source projects shaped how the proxy is built:

- [Temporal](https://github.com/temporalio/temporal): how a server on PostgreSQL is divided
  into components, its development server, and its security model.
- [ReadySet](https://github.com/readysettech/readyset): how a production Rust service is put
  together, and how to declare, record, and export metrics in Rust.

## Development

Axon Postgres Proxy was co-authored by Claude, Anthropic's AI.

## License

Apache License 2.0; see `LICENSE`. `NOTICE` lists the material from others that the repository
includes. Axon Postgres Proxy is an independent project, not affiliated with, sponsored by, or
endorsed by AxonIQ B.V.
