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

## Running it

Ask an AI coding assistant to build and run it for you. Point it at this repository and tell it
where your PostgreSQL is. It will work out the rest.

## Performance

The performance tests, and how to run them, are in [`perf/README.md`](perf/README.md).

## Tests

[`tests/README.md`](tests/README.md) covers the Rust tests, and
[`tests/connector-acceptance/README.md`](tests/connector-acceptance/README.md) covers the Java
connector's own tests, which run against the proxy.

## Development

Axon Postgres Proxy was co-authored by Claude, Anthropic's AI.

## License

Apache License 2.0; see `LICENSE`. `NOTICE` lists the material from others that the repository
includes. Axon Postgres Proxy is an independent project, not affiliated with, sponsored by, or
endorsed by AxonIQ B.V.
