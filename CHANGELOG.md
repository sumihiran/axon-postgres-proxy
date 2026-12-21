# Changelog

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Metrics: duration of tagged reads, and the events they returned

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

[0.1.0-alpha.1]: https://github.com/sumihiran/axon-postgres-proxy/releases/tag/v0.1.0-alpha.1
