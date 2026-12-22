# Changelog

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.1.0-alpha.3] - 2026-12-22

Docker and Compose can see whether a node serves, and a node with connected clients stops when asked.
A database of `0.1.0-alpha.2` works as it is.

### Added

- Health check in the image: `docker ps` shows whether the node serves, and Compose can wait for it
  with `condition: service_healthy`
- `GET /health` on the metrics port as well, without TLS, for probes
- Shell and BusyBox tools in the image, `wget` among them
- `AXON_POSTGRES_PROXY_SHUTDOWN_DRAIN_MS`: longest wait for clients to leave when a node stops, 1
  second by default

### Fixed

- A node with connected clients never finished stopping, and the container runtime had to kill it
- The standalone web UI ignored the signal container runtimes stop it with

## [0.1.0-alpha.2] - 2026-12-21

A node reads a history it has read before two to three times as fast, at 50 and 200 events. See the [report](https://github.com/sumihiran/axon-postgres-proxy/blob/v0.1.0-alpha.2/perf/reports/2026-12-21-tagged-reads-aws.md).
A database of `0.1.0-alpha.1` works as it is.

### Added

- Memory for the bodies of events a node has read (`AXON_POSTGRES_PROXY_EVENT_CACHE_MB`, 256 MiB
  by default, 0 for none). A tagged read made before with the same criteria asks PostgreSQL only
  which events match. A node may use that much more memory than before
- Metrics: duration of tagged reads, events they returned, and use of the memory for bodies

### Changed

- mimalloc is the server's memory allocator

## [0.1.0-alpha.1] - 2026-12-20

First alpha. See the [quick start and limits](https://github.com/sumihiran/axon-postgres-proxy/blob/v0.1.0-alpha.1/README.md#quick-start).

### Added

- Event store with DCB on PostgreSQL
- Snapshots
- Persistent streams
- Event processor administration
- Web UI
- Development server without PostgreSQL (`start-dev`)
- Access tokens, OIDC, and TLS, to PostgreSQL included
- Prometheus metrics and OpenTelemetry export

[0.1.0-alpha.3]: https://github.com/sumihiran/axon-postgres-proxy/releases/tag/v0.1.0-alpha.3
[0.1.0-alpha.2]: https://github.com/sumihiran/axon-postgres-proxy/releases/tag/v0.1.0-alpha.2
[0.1.0-alpha.1]: https://github.com/sumihiran/axon-postgres-proxy/releases/tag/v0.1.0-alpha.1
