# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T14:21:01.015687414Z |
| Profile | baseline (30 s warm-up, 60 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Run | 1 of 3, every scenario on a target started anew with empty storage |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=flushed PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 1767 | 1767 | 0.55 | 0.61 | 0.69 | 1.97 | 34.43 | 0 |
| append-single-16-writers | append | 11542 | 11542 | 1.15 | 2.62 | 3.04 | 18.45 | 518.40 | 0 |
| append-single-64-writers | append | 27565 | 27565 | 1.96 | 2.97 | 4.95 | 41.12 | 720.89 | 0 |
| append-batch-100 | append | 953 | 95295 | 11.99 | 17.12 | 47.20 | 716.80 | 1374.21 | 0 |
| append-aggregate-16-writers | append | 9239 | 9239 | 1.45 | 2.62 | 3.17 | 33.95 | 437.50 | 0 |
| append-large-payload | append | 5918 | 5918 | 2.56 | 3.31 | 4.14 | 5.69 | 39.71 | 0 |
| append-at-1000-per-second | append | 1000 | 1000 | 0.66 | 0.74 | 2.55 | 17.05 | 33.76 | 0 |
| event-sourcing-short-history | append | 2217 | 2217 | 3.77 | 5.46 | 7.05 | 27.89 | 38.30 | 0 |
| event-sourcing-short-history | cycle | 2217 | 2217 | 6.92 | 9.91 | 13.19 | 30.99 | 44.77 | 0 |
| event-sourcing-short-history | load | 2217 | 220075 | 3.06 | 5.43 | 7.88 | 10.29 | 15.86 | 0 |
| event-sourcing-long-history | append | 662 | 662 | 6.33 | 10.65 | 14.90 | 23.54 | 38.69 | 0 |
| event-sourcing-long-history | cycle | 662 | 662 | 23.52 | 33.22 | 43.20 | 52.26 | 68.93 | 0 |
| event-sourcing-long-history | load | 662 | 304516 | 16.88 | 25.60 | 34.24 | 42.40 | 53.98 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 280000 | 711.17 | 717.82 | 721.92 | 721.92 | 721.92 | 0 |
| catch-up-1-subscriber | read-1000 | 281 | 281133 | 3.56 | 3.89 | 4.50 | 5.12 | 9.34 | 0 |
| catch-up-4-subscribers | full-pass | 3 | 616667 | 1293.31 | 1314.82 | 1326.08 | 1339.39 | 1339.39 | 0 |
| catch-up-4-subscribers | read-1000 | 618 | 618050 | 6.36 | 7.98 | 10.06 | 12.39 | 14.87 | 0 |
| live-stream-500-per-second | append | 500 | 500 | 0.70 | 0.77 | 0.89 | 2.67 | 28.89 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000 | 0.61 | 0.68 | 0.81 | 2.04 | 28.82 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000 | 0.72 | 0.84 | 1.89 | 23.89 | 37.92 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000 | 0.64 | 0.76 | 1.66 | 23.92 | 38.30 | 0 |
| tagged-append-16-writers | append | 4504 | 4504 | 2.20 | 2.98 | 3.93 | 25.18 | 43.17 | 0 |
| tagged-append-16-writers | cycle | 4504 | 4504 | 3.42 | 4.55 | 5.98 | 26.66 | 46.14 | 0 |
| tagged-append-16-writers | source | 4504 | 276232 | 1.18 | 1.96 | 2.88 | 3.85 | 7.52 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | 4.00 | 3579.59 | 0.68 | 11277.02 | 128.79 | 0.18 | 1.24 | 0.56 |
| append-single-16-writers | 7.00 | 2979.88 | 0.80 | 11010.42 | 799.03 | 0.90 | 2.06 | 1.26 |
| append-single-64-writers | 9.00 | 1832.46 | 0.79 | 10403.80 | 1908.34 | 1.76 | 2.66 | 1.86 |
| append-batch-100 | 7.00 | 278.03 | 0.77 | 9581.49 | 6124.69 | 0.24 | 1.15 | 0.37 |
| append-aggregate-16-writers | 6.00 | 2360.02 | 0.82 | 10702.46 | 996.61 | 0.75 | 1.86 | 1.05 |
| append-large-payload | 5.00 | 1531.61 | 0.94 | 10240.19 | 244.58 | 0.55 | 1.76 | 0.82 |
| append-at-1000-per-second | 5.00 | 2023.68 | 0.41 | 10506.44 | 76.89 | 0.13 | 0.71 | 0.30 |
| event-sourcing-short-history | 16.00 | 3188.00 | 2.34 | 455659.05 | 333.96 | 0.70 | 3.74 | 1.40 |
| event-sourcing-long-history | 16.00 | 1975.73 | 2.52 | 626226.42 | 151.57 | 0.44 | 3.90 | 1.38 |
| catch-up-1-subscriber | 5.00 | 1146.29 | 0.62 | 289144.80 | 162.97 | 0.31 | 2.01 | 1.39 |
| catch-up-4-subscribers | 11.00 | 2469.24 | 1.23 | 623904.90 | 162.78 | 0.63 | 3.72 | 2.48 |
| live-stream-500-per-second | 5.00 | 1042.15 | 0.24 | 9993.03 | 42.96 | 0.11 | 0.47 | 0.22 |
| live-stream-2000-per-second | 6.00 | 3995.90 | 0.82 | 11504.93 | 146.68 | 0.39 | 1.74 | 0.92 |
| tagged-append-16-writers | 15.00 | 6200.68 | 1.60 | 305703.90 | 429.43 | 1.11 | 3.56 | 1.96 |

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

