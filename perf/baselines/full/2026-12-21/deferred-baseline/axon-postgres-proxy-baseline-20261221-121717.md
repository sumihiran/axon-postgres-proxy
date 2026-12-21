# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T12:17:17.92375319Z |
| Profile | baseline (30 s warm-up, 60 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Run | 1 of 3, every scenario on a target started anew with empty storage |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 2275 | 2275 | 0.43 | 0.48 | 0.54 | 0.65 | 1.69 | 0 |
| append-single-16-writers | append | 16391 | 16391 | 0.90 | 1.19 | 1.54 | 4.73 | 134.78 | 0 |
| append-single-64-writers | append | 35609 | 35609 | 1.71 | 2.31 | 3.12 | 4.24 | 472.32 | 0 |
| append-batch-100 | append | 1040 | 104012 | 11.73 | 13.56 | 52.61 | 638.98 | 2064.38 | 0 |
| append-aggregate-16-writers | append | 13155 | 13155 | 1.17 | 1.45 | 1.94 | 3.71 | 326.14 | 0 |
| append-large-payload | append | 6765 | 6765 | 2.30 | 2.65 | 3.63 | 4.54 | 6.60 | 0 |
| append-at-1000-per-second | append | 1000 | 1000 | 0.53 | 0.58 | 0.67 | 1.05 | 3.03 | 0 |
| event-sourcing-short-history | append | 2135 | 2135 | 2.96 | 4.75 | 6.39 | 7.84 | 11.66 | 0 |
| event-sourcing-short-history | cycle | 2135 | 2135 | 7.19 | 10.72 | 14.38 | 17.79 | 24.40 | 0 |
| event-sourcing-short-history | load | 2135 | 211126 | 4.10 | 7.09 | 10.35 | 13.38 | 19.04 | 0 |
| event-sourcing-long-history | append | 638 | 638 | 3.97 | 7.90 | 11.86 | 15.09 | 19.30 | 0 |
| event-sourcing-long-history | cycle | 638 | 638 | 24.40 | 34.11 | 43.90 | 52.77 | 70.66 | 0 |
| event-sourcing-long-history | load | 638 | 287474 | 20.00 | 28.91 | 38.11 | 46.43 | 61.41 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 273333 | 729.60 | 748.03 | 763.90 | 763.90 | 763.90 | 0 |
| catch-up-1-subscriber | read-1000 | 273 | 273083 | 3.66 | 4.03 | 4.66 | 5.13 | 6.83 | 0 |
| catch-up-4-subscribers | full-pass | 3 | 613333 | 1308.67 | 1330.17 | 1347.58 | 1350.65 | 1350.65 | 0 |
| catch-up-4-subscribers | read-1000 | 610 | 609867 | 6.43 | 8.10 | 10.22 | 12.49 | 15.99 | 0 |
| live-stream-500-per-second | append | 500 | 500 | 0.59 | 0.66 | 0.76 | 1.11 | 1.86 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000 | 0.50 | 0.57 | 0.67 | 1.01 | 1.93 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000 | 0.54 | 0.61 | 0.70 | 1.38 | 4.34 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000 | 0.46 | 0.53 | 0.61 | 1.23 | 4.28 | 0 |
| tagged-append-16-writers | append | 4597 | 4597 | 1.78 | 2.58 | 3.48 | 4.63 | 9.05 | 0 |
| tagged-append-16-writers | cycle | 4597 | 4597 | 3.36 | 4.66 | 6.30 | 8.10 | 11.68 | 0 |
| tagged-append-16-writers | source | 4597 | 293773 | 1.50 | 2.53 | 3.81 | 5.29 | 9.41 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | 5.00 | 4590.51 | 0.78 | 11833.92 | 163.19 | 0.22 | 1.51 | 0.73 |
| append-single-16-writers | 8.00 | 4750.83 | 1.14 | 12272.71 | 1142.11 | 1.31 | 2.93 | 1.78 |
| append-single-64-writers | 9.00 | 2737.19 | 1.03 | 10912.14 | 2448.18 | 2.30 | 3.41 | 2.38 |
| append-batch-100 | 6.00 | 300.75 | 0.94 | 9665.83 | 7170.29 | 0.28 | 1.37 | 0.43 |
| append-aggregate-16-writers | 7.00 | 3514.08 | 1.15 | 11333.14 | 1400.16 | 1.05 | 2.67 | 1.51 |
| append-large-payload | 6.00 | 1775.56 | 1.07 | 10380.56 | 279.71 | 0.64 | 2.04 | 0.97 |
| append-at-1000-per-second | 4.00 | 2042.12 | 0.39 | 10507.64 | 76.94 | 0.14 | 0.69 | 0.30 |
| event-sourcing-short-history | 17.00 | 3400.56 | 2.43 | 438697.37 | 331.54 | 0.72 | 3.84 | 1.41 |
| event-sourcing-long-history | 17.00 | 2064.58 | 2.50 | 592813.25 | 147.03 | 0.43 | 3.91 | 1.41 |
| catch-up-1-subscriber | 5.00 | 1106.54 | 0.62 | 279168.81 | 163.14 | 0.30 | 1.98 | 1.36 |
| catch-up-4-subscribers | 12.00 | 2436.22 | 1.23 | 615595.47 | 162.92 | 0.63 | 3.72 | 2.48 |
| live-stream-500-per-second | 4.00 | 1043.51 | 0.23 | 10011.12 | 42.73 | 0.12 | 0.47 | 0.23 |
| live-stream-2000-per-second | 6.00 | 4007.49 | 0.70 | 11506.78 | 146.03 | 0.39 | 1.63 | 0.93 |
| tagged-append-16-writers | 18.00 | 6893.07 | 1.75 | 325801.58 | 441.21 | 1.19 | 3.79 | 2.04 |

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

