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

One node of the proxy and its PostgreSQL, with 2 CPUs and 2 GB each, on an AWS `c6id.4xlarge`
(the `baseline` profile, median of 3 runs, no errors):

| | Median | p99 |
| --- | ---: | ---: |
| Appends/s, 1 writer | 715 | 1.53 ms |
| Appends/s, 64 writers | 27,782 | 3.44 ms |
| Events/s, batches of 100 | 101,947 | 21.98 ms per batch |
| Catch-up events/s, 4 subscribers | 435,200 | 13.28 ms per 1,000 |
| Live delivery at 2,000 events/s | — | 0.88 ms |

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
