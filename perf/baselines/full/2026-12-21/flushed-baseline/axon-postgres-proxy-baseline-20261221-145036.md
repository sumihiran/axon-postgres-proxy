# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T14:50:36.080129163Z |
| Profile | baseline (30 s warm-up, 60 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Run | 2 of 3, every scenario on a target started anew with empty storage |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=flushed PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 1723 | 1723 | 0.57 | 0.63 | 0.71 | 1.70 | 33.70 | 0 |
| append-single-16-writers | append | 11555 | 11555 | 1.15 | 2.62 | 3.05 | 9.50 | 85.18 | 0 |
| append-single-64-writers | append | 26237 | 26237 | 1.97 | 3.08 | 5.44 | 40.26 | 828.93 | 0 |
| append-batch-100 | append | 955 | 95457 | 12.26 | 17.95 | 52.77 | 657.41 | 1599.49 | 0 |
| append-aggregate-16-writers | append | 9396 | 9396 | 1.47 | 2.63 | 3.19 | 30.29 | 236.67 | 0 |
| append-large-payload | append | 5971 | 5971 | 2.54 | 3.29 | 4.11 | 5.32 | 37.85 | 0 |
| append-at-1000-per-second | append | 1000 | 1000 | 0.65 | 0.72 | 0.86 | 16.54 | 33.76 | 0 |
| event-sourcing-short-history | append | 2207 | 2207 | 3.79 | 5.47 | 7.08 | 29.93 | 39.01 | 0 |
| event-sourcing-short-history | cycle | 2207 | 2207 | 6.95 | 9.94 | 13.34 | 33.22 | 45.50 | 0 |
| event-sourcing-short-history | load | 2207 | 218265 | 3.07 | 5.46 | 7.91 | 10.29 | 14.91 | 0 |
| event-sourcing-long-history | append | 662 | 662 | 6.36 | 10.82 | 14.94 | 21.34 | 35.45 | 0 |
| event-sourcing-long-history | cycle | 662 | 662 | 23.52 | 33.28 | 42.91 | 52.48 | 63.90 | 0 |
| event-sourcing-long-history | load | 662 | 303906 | 16.85 | 25.50 | 34.30 | 43.20 | 55.30 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 280000 | 710.65 | 717.31 | 728.58 | 728.58 | 728.58 | 0 |
| catch-up-1-subscriber | read-1000 | 281 | 281167 | 3.56 | 3.89 | 4.47 | 5.12 | 6.75 | 0 |
| catch-up-4-subscribers | full-pass | 3 | 613333 | 1299.45 | 1320.96 | 1344.51 | 1352.70 | 1352.70 | 0 |
| catch-up-4-subscribers | read-1000 | 614 | 613900 | 6.39 | 8.03 | 10.10 | 12.35 | 20.80 | 0 |
| live-stream-500-per-second | append | 500 | 500 | 0.70 | 0.77 | 0.92 | 3.30 | 29.39 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000 | 0.61 | 0.68 | 0.82 | 2.34 | 29.30 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000 | 0.72 | 0.89 | 2.84 | 23.14 | 34.53 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000 | 0.64 | 0.80 | 2.60 | 23.49 | 34.88 | 0 |
| tagged-append-16-writers | append | 4557 | 4557 | 2.17 | 2.94 | 3.88 | 26.25 | 67.39 | 0 |
| tagged-append-16-writers | cycle | 4557 | 4557 | 3.38 | 4.50 | 5.92 | 28.09 | 68.80 | 0 |
| tagged-append-16-writers | source | 4557 | 280185 | 1.16 | 1.94 | 2.84 | 3.83 | 6.61 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | 5.00 | 3480.22 | 0.67 | 11245.12 | 126.64 | 0.17 | 1.22 | 0.55 |
| append-single-16-writers | 7.00 | 2959.68 | 0.80 | 11042.73 | 802.61 | 0.90 | 2.06 | 1.26 |
| append-single-64-writers | 9.00 | 1747.80 | 0.76 | 10359.90 | 1858.61 | 1.71 | 2.52 | 1.77 |
| append-batch-100 | 5.00 | 281.54 | 0.78 | 9584.46 | 6216.44 | 0.24 | 1.16 | 0.38 |
| append-aggregate-16-writers | 7.00 | 2409.93 | 0.84 | 10723.15 | 1003.26 | 0.76 | 1.91 | 1.07 |
| append-large-payload | 6.00 | 1549.69 | 0.94 | 10265.97 | 249.26 | 0.56 | 1.77 | 0.83 |
| append-at-1000-per-second | 5.00 | 2038.75 | 0.42 | 10499.14 | 76.71 | 0.14 | 0.71 | 0.30 |
| event-sourcing-short-history | 17.00 | 3155.19 | 2.35 | 453758.36 | 334.52 | 0.70 | 3.74 | 1.39 |
| event-sourcing-long-history | 17.00 | 1959.17 | 2.52 | 619485.39 | 151.29 | 0.44 | 3.89 | 1.38 |
| catch-up-1-subscriber | 6.00 | 1136.58 | 0.62 | 286737.53 | 163.03 | 0.31 | 2.00 | 1.38 |
| catch-up-4-subscribers | 9.00 | 2453.76 | 1.25 | 619977.98 | 162.87 | 0.63 | 3.71 | 2.46 |
| live-stream-500-per-second | 5.00 | 1025.37 | 0.24 | 9981.02 | 42.97 | 0.10 | 0.47 | 0.22 |
| live-stream-2000-per-second | 7.00 | 3947.86 | 0.83 | 11489.37 | 146.63 | 0.39 | 1.73 | 0.90 |
| tagged-append-16-writers | 14.00 | 6280.31 | 1.60 | 309928.37 | 433.85 | 1.12 | 3.57 | 1.97 |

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

