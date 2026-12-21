# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T13:16:27.420650299Z |
| Profile | baseline (30 s warm-up, 60 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Run | 3 of 3, every scenario on a target started anew with empty storage |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 2303 | 2303 | 0.43 | 0.47 | 0.54 | 0.64 | 3.17 | 0 |
| append-single-16-writers | append | 16440 | 16440 | 0.90 | 1.19 | 1.55 | 3.14 | 123.65 | 0 |
| append-single-64-writers | append | 35751 | 35751 | 1.70 | 2.29 | 3.11 | 4.29 | 310.27 | 0 |
| append-batch-100 | append | 1058 | 105763 | 11.58 | 13.59 | 54.66 | 678.91 | 1102.85 | 0 |
| append-aggregate-16-writers | append | 13443 | 13443 | 1.14 | 1.42 | 1.90 | 3.77 | 274.18 | 0 |
| append-large-payload | append | 7009 | 7009 | 2.22 | 2.54 | 3.45 | 4.35 | 6.75 | 0 |
| append-at-1000-per-second | append | 1000 | 1000 | 0.51 | 0.56 | 0.65 | 0.97 | 3.09 | 0 |
| event-sourcing-short-history | append | 2171 | 2171 | 2.82 | 4.58 | 6.18 | 7.61 | 12.79 | 0 |
| event-sourcing-short-history | cycle | 2171 | 2171 | 7.09 | 10.52 | 14.19 | 17.41 | 26.43 | 0 |
| event-sourcing-short-history | load | 2171 | 216018 | 4.14 | 7.09 | 10.41 | 13.36 | 19.45 | 0 |
| event-sourcing-long-history | append | 653 | 653 | 3.78 | 7.63 | 11.65 | 14.80 | 18.70 | 0 |
| event-sourcing-long-history | cycle | 653 | 653 | 23.84 | 33.31 | 42.69 | 49.98 | 70.33 | 0 |
| event-sourcing-long-history | load | 653 | 298658 | 19.61 | 28.37 | 37.34 | 44.09 | 53.12 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 276667 | 722.43 | 729.09 | 732.67 | 732.67 | 732.67 | 0 |
| catch-up-1-subscriber | read-1000 | 277 | 276550 | 3.62 | 3.97 | 4.58 | 5.41 | 6.84 | 0 |
| catch-up-4-subscribers | full-pass | 3 | 623333 | 1280.00 | 1300.48 | 1324.03 | 1329.15 | 1329.15 | 0 |
| catch-up-4-subscribers | read-1000 | 624 | 624000 | 6.29 | 7.91 | 9.95 | 12.30 | 17.15 | 0 |
| live-stream-500-per-second | append | 500 | 500 | 0.55 | 0.62 | 0.71 | 1.04 | 1.77 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000 | 0.47 | 0.53 | 0.62 | 0.95 | 1.68 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000 | 0.52 | 0.59 | 0.69 | 1.54 | 6.29 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000 | 0.44 | 0.51 | 0.61 | 1.41 | 6.33 | 0 |
| tagged-append-16-writers | append | 4622 | 4622 | 1.77 | 2.55 | 3.41 | 4.46 | 8.25 | 0 |
| tagged-append-16-writers | cycle | 4622 | 4622 | 3.35 | 4.61 | 6.19 | 7.97 | 13.75 | 0 |
| tagged-append-16-writers | source | 4622 | 299543 | 1.51 | 2.52 | 3.71 | 5.06 | 10.48 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | 5.00 | 4648.93 | 0.78 | 11835.31 | 166.36 | 0.22 | 1.51 | 0.72 |
| append-single-16-writers | 10.00 | 4747.31 | 1.14 | 12174.76 | 1151.58 | 1.31 | 2.92 | 1.77 |
| append-single-64-writers | 10.00 | 2711.07 | 1.03 | 10855.39 | 2475.09 | 2.30 | 3.40 | 2.37 |
| append-batch-100 | 6.00 | 307.58 | 0.94 | 9830.85 | 7347.30 | 0.28 | 1.37 | 0.44 |
| append-aggregate-16-writers | 7.00 | 3587.07 | 1.15 | 11383.68 | 1426.52 | 1.06 | 2.68 | 1.52 |
| append-large-payload | 7.00 | 1838.24 | 1.07 | 10407.92 | 290.47 | 0.64 | 2.01 | 0.95 |
| append-at-1000-per-second | 4.00 | 2042.27 | 0.38 | 10502.95 | 77.19 | 0.13 | 0.67 | 0.29 |
| event-sourcing-short-history | 18.00 | 3448.93 | 2.40 | 442715.68 | 334.80 | 0.71 | 3.81 | 1.41 |
| event-sourcing-long-history | 17.00 | 2125.44 | 2.52 | 609999.59 | 150.34 | 0.43 | 3.91 | 1.39 |
| catch-up-1-subscriber | 5.00 | 1128.42 | 0.62 | 284703.42 | 162.93 | 0.31 | 1.99 | 1.37 |
| catch-up-4-subscribers | 10.00 | 2492.64 | 1.22 | 629815.27 | 162.84 | 0.64 | 3.71 | 2.49 |
| live-stream-500-per-second | 2.00 | 1042.97 | 0.23 | 9995.98 | 42.95 | 0.11 | 0.45 | 0.23 |
| live-stream-2000-per-second | 5.00 | 4040.15 | 0.69 | 11538.08 | 146.67 | 0.39 | 1.60 | 0.91 |
| tagged-append-16-writers | 18.00 | 6864.37 | 1.76 | 326098.10 | 448.54 | 1.20 | 3.83 | 2.07 |

## Scenarios

### append-single-1-writer

```toml
name = "append-single-1-writer"
kind = "append"
writers = 1
batch = 1
payload_bytes = 512
aggregates = false
```

### append-single-16-writers

```toml
name = "append-single-16-writers"
kind = "append"
writers = 16
batch = 1
payload_bytes = 512
aggregates = false
```

### append-single-64-writers

```toml
name = "append-single-64-writers"
kind = "append"
writers = 64
batch = 1
payload_bytes = 512
aggregates = false
```

### append-batch-100

```toml
name = "append-batch-100"
kind = "append"
writers = 16
batch = 100
payload_bytes = 512
aggregates = false
```

### append-aggregate-16-writers

```toml
name = "append-aggregate-16-writers"
kind = "append"
writers = 16
batch = 1
payload_bytes = 512
aggregates = true
```

### append-large-payload

```toml
name = "append-large-payload"
kind = "append"
writers = 16
batch = 1
payload_bytes = 16384
aggregates = false
```

### append-at-1000-per-second

```toml
name = "append-at-1000-per-second"
kind = "append"
writers = 32
rate = 1000.0
batch = 1
payload_bytes = 512
aggregates = false
```

### event-sourcing-short-history

```toml
name = "event-sourcing-short-history"
kind = "event-sourcing"
writers = 16
aggregates = 2000
history = 10
payload_bytes = 512
```

### event-sourcing-long-history

```toml
name = "event-sourcing-long-history"
kind = "event-sourcing"
writers = 16
aggregates = 200
history = 200
payload_bytes = 512
```

### catch-up-1-subscriber

```toml
name = "catch-up-1-subscriber"
kind = "catch-up"
events = 200000
subscribers = 1
permits = 5000
payload_bytes = 512
```

### catch-up-4-subscribers

```toml
name = "catch-up-4-subscribers"
kind = "catch-up"
events = 200000
subscribers = 4
permits = 5000
payload_bytes = 512
```

### live-stream-500-per-second

```toml
name = "live-stream-500-per-second"
kind = "live-stream"
writers = 8
rate = 500.0
subscribers = 4
payload_bytes = 512
```

### live-stream-2000-per-second

```toml
name = "live-stream-2000-per-second"
kind = "live-stream"
writers = 32
rate = 2000.0
subscribers = 4
payload_bytes = 512
```

### tagged-append-16-writers

```toml
name = "tagged-append-16-writers"
kind = "tagged-append"
writers = 16
entities = 5000
history = 0
steps = "cycle"
payload_bytes = 512
```

