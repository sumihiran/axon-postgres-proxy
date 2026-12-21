# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T15:20:11.946129959Z |
| Profile | baseline (30 s warm-up, 60 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Run | 3 of 3, every scenario on a target started anew with empty storage |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=flushed PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 1743 | 1743 | 0.56 | 0.62 | 0.70 | 2.05 | 34.56 | 0 |
| append-single-16-writers | append | 11661 | 11661 | 1.15 | 2.60 | 3.02 | 6.03 | 122.69 | 0 |
| append-single-64-writers | append | 27443 | 27443 | 1.93 | 2.93 | 4.75 | 42.40 | 993.28 | 0 |
| append-batch-100 | append | 967 | 96737 | 12.06 | 17.04 | 47.33 | 672.25 | 900.10 | 0 |
| append-aggregate-16-writers | append | 9189 | 9189 | 1.45 | 2.61 | 3.15 | 34.30 | 567.29 | 0 |
| append-large-payload | append | 5948 | 5948 | 2.55 | 3.28 | 4.15 | 5.82 | 41.22 | 0 |
| append-at-1000-per-second | append | 1000 | 1000 | 0.66 | 0.74 | 0.86 | 8.60 | 28.78 | 0 |
| event-sourcing-short-history | append | 2201 | 2201 | 3.77 | 5.48 | 7.09 | 31.98 | 41.79 | 0 |
| event-sourcing-short-history | cycle | 2201 | 2201 | 6.96 | 9.98 | 13.36 | 34.85 | 49.25 | 0 |
| event-sourcing-short-history | load | 2201 | 218389 | 3.08 | 5.50 | 8.00 | 10.44 | 18.22 | 0 |
| event-sourcing-long-history | append | 663 | 663 | 6.37 | 10.75 | 14.79 | 34.30 | 47.58 | 0 |
| event-sourcing-long-history | cycle | 663 | 663 | 23.45 | 33.18 | 43.30 | 54.85 | 79.81 | 0 |
| event-sourcing-long-history | load | 663 | 304959 | 16.77 | 25.50 | 34.27 | 42.66 | 56.16 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 280000 | 716.80 | 727.04 | 736.77 | 736.77 | 736.77 | 0 |
| catch-up-1-subscriber | read-1000 | 279 | 278767 | 3.59 | 3.94 | 4.50 | 5.15 | 7.25 | 0 |
| catch-up-4-subscribers | full-pass | 3 | 616667 | 1288.19 | 1309.69 | 1327.10 | 1328.13 | 1328.13 | 0 |
| catch-up-4-subscribers | read-1000 | 620 | 619883 | 6.33 | 7.97 | 10.03 | 12.08 | 15.65 | 0 |
| live-stream-500-per-second | append | 500 | 500 | 0.69 | 0.76 | 0.89 | 2.99 | 28.85 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000 | 0.60 | 0.67 | 0.80 | 1.77 | 28.78 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000 | 0.74 | 0.88 | 1.90 | 23.57 | 36.99 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000 | 0.66 | 0.79 | 1.71 | 23.76 | 37.47 | 0 |
| tagged-append-16-writers | append | 4524 | 4524 | 2.18 | 2.97 | 3.89 | 24.86 | 84.22 | 0 |
| tagged-append-16-writers | cycle | 4524 | 4524 | 3.40 | 4.54 | 5.93 | 26.08 | 84.86 | 0 |
| tagged-append-16-writers | source | 4524 | 279306 | 1.17 | 1.96 | 2.87 | 3.88 | 8.99 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | 5.00 | 3499.31 | 0.67 | 11243.29 | 127.37 | 0.18 | 1.23 | 0.56 |
| append-single-16-writers | 6.00 | 2997.69 | 0.81 | 11029.08 | 805.29 | 0.91 | 2.09 | 1.28 |
| append-single-64-writers | 10.00 | 1820.31 | 0.79 | 10386.54 | 1913.91 | 1.78 | 2.65 | 1.86 |
| append-batch-100 | 6.00 | 282.76 | 0.78 | 9595.53 | 6141.15 | 0.24 | 1.17 | 0.38 |
| append-aggregate-16-writers | 8.00 | 2361.58 | 0.81 | 10699.86 | 996.72 | 0.75 | 1.86 | 1.05 |
| append-large-payload | 6.00 | 1540.31 | 0.94 | 10257.83 | 248.69 | 0.55 | 1.76 | 0.82 |
| append-at-1000-per-second | 5.00 | 2038.58 | 0.42 | 10503.44 | 76.85 | 0.13 | 0.72 | 0.30 |
| event-sourcing-short-history | 16.00 | 3133.00 | 2.34 | 452015.41 | 335.58 | 0.70 | 3.74 | 1.39 |
| event-sourcing-long-history | 17.00 | 1956.69 | 2.51 | 619608.31 | 151.56 | 0.44 | 3.89 | 1.38 |
| catch-up-1-subscriber | 6.00 | 1128.24 | 0.62 | 284612.37 | 162.90 | 0.31 | 2.00 | 1.37 |
| catch-up-4-subscribers | 9.00 | 2469.27 | 1.24 | 623916.31 | 162.82 | 0.63 | 3.71 | 2.48 |
| live-stream-500-per-second | 4.00 | 1042.36 | 0.24 | 9992.97 | 42.97 | 0.10 | 0.47 | 0.23 |
| live-stream-2000-per-second | 6.00 | 3985.81 | 0.83 | 11495.88 | 146.65 | 0.39 | 1.75 | 0.92 |
| tagged-append-16-writers | 15.00 | 6223.98 | 1.60 | 309251.20 | 431.81 | 1.12 | 3.56 | 1.96 |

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

