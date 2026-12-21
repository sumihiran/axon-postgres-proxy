# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T12:46:52.714693398Z |
| Profile | baseline (30 s warm-up, 60 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Run | 2 of 3, every scenario on a target started anew with empty storage |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 2269 | 2269 | 0.43 | 0.48 | 0.55 | 0.66 | 2.04 | 0 |
| append-single-16-writers | append | 16315 | 16315 | 0.91 | 1.20 | 1.56 | 3.85 | 110.59 | 0 |
| append-single-64-writers | append | 34996 | 34996 | 1.73 | 2.34 | 3.16 | 4.30 | 624.64 | 0 |
| append-batch-100 | append | 1062 | 106213 | 11.97 | 14.13 | 53.28 | 589.82 | 1102.85 | 0 |
| append-aggregate-16-writers | append | 13147 | 13147 | 1.17 | 1.46 | 1.95 | 3.74 | 313.09 | 0 |
| append-large-payload | append | 6874 | 6874 | 2.27 | 2.60 | 3.51 | 4.41 | 6.36 | 0 |
| append-at-1000-per-second | append | 1000 | 1000 | 0.51 | 0.57 | 0.66 | 1.01 | 2.46 | 0 |
| event-sourcing-short-history | append | 2178 | 2178 | 2.90 | 4.62 | 6.17 | 7.61 | 13.50 | 0 |
| event-sourcing-short-history | cycle | 2178 | 2178 | 7.05 | 10.47 | 14.11 | 17.33 | 22.96 | 0 |
| event-sourcing-short-history | load | 2178 | 216565 | 4.05 | 6.94 | 10.20 | 13.31 | 19.09 | 0 |
| event-sourcing-long-history | append | 649 | 649 | 3.85 | 7.62 | 11.61 | 14.57 | 18.96 | 0 |
| event-sourcing-long-history | cycle | 649 | 649 | 24.05 | 33.41 | 42.66 | 50.34 | 61.47 | 0 |
| event-sourcing-long-history | load | 649 | 294752 | 19.74 | 28.56 | 37.05 | 44.67 | 59.13 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 270000 | 739.84 | 747.01 | 754.17 | 754.17 | 754.17 | 0 |
| catch-up-1-subscriber | read-1000 | 270 | 270250 | 3.70 | 4.07 | 4.65 | 5.38 | 7.20 | 0 |
| catch-up-4-subscribers | full-pass | 3 | 620000 | 1290.24 | 1312.77 | 1335.30 | 1345.54 | 1345.54 | 0 |
| catch-up-4-subscribers | read-1000 | 620 | 619550 | 6.33 | 7.97 | 10.02 | 12.02 | 18.24 | 0 |
| live-stream-500-per-second | append | 500 | 500 | 0.55 | 0.62 | 0.71 | 1.07 | 1.65 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000 | 0.46 | 0.53 | 0.62 | 0.99 | 1.62 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000 | 0.53 | 0.60 | 0.69 | 1.25 | 2.94 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000 | 0.45 | 0.52 | 0.61 | 1.12 | 2.83 | 0 |
| tagged-append-16-writers | append | 4624 | 4624 | 1.77 | 2.55 | 3.40 | 4.42 | 10.78 | 0 |
| tagged-append-16-writers | cycle | 4624 | 4624 | 3.34 | 4.61 | 6.24 | 7.89 | 13.13 | 0 |
| tagged-append-16-writers | source | 4624 | 299525 | 1.51 | 2.52 | 3.75 | 5.16 | 10.94 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | 4.00 | 4577.25 | 0.78 | 11800.37 | 162.69 | 0.23 | 1.49 | 0.72 |
| append-single-16-writers | 8.00 | 4729.66 | 1.14 | 12037.53 | 1137.18 | 1.31 | 2.92 | 1.78 |
| append-single-64-writers | 11.00 | 2637.44 | 1.03 | 10832.83 | 2411.06 | 2.28 | 3.38 | 2.35 |
| append-batch-100 | 6.00 | 306.59 | 0.96 | 9798.92 | 7269.39 | 0.29 | 1.42 | 0.46 |
| append-aggregate-16-writers | 8.00 | 3502.81 | 1.15 | 11362.68 | 1398.79 | 1.05 | 2.66 | 1.51 |
| append-large-payload | 6.00 | 1806.83 | 1.07 | 10397.07 | 283.15 | 0.64 | 2.02 | 0.95 |
| append-at-1000-per-second | 4.00 | 2042.00 | 0.38 | 10495.53 | 76.15 | 0.13 | 0.67 | 0.30 |
| event-sourcing-short-history | 17.00 | 3456.73 | 2.43 | 449607.08 | 334.15 | 0.71 | 3.85 | 1.42 |
| event-sourcing-long-history | 17.00 | 2114.37 | 2.52 | 604831.63 | 148.55 | 0.43 | 3.91 | 1.39 |
| catch-up-1-subscriber | 6.00 | 1088.27 | 0.63 | 274533.95 | 163.19 | 0.30 | 1.97 | 1.34 |
| catch-up-4-subscribers | 10.00 | 2475.12 | 1.24 | 625406.66 | 162.97 | 0.63 | 3.71 | 2.48 |
| live-stream-500-per-second | 5.00 | 1043.41 | 0.23 | 10028.37 | 42.77 | 0.11 | 0.46 | 0.23 |
| live-stream-2000-per-second | 5.00 | 4041.66 | 0.72 | 11541.34 | 146.20 | 0.39 | 1.61 | 0.89 |
| tagged-append-16-writers | 18.00 | 6942.47 | 1.77 | 328767.81 | 446.40 | 1.20 | 3.83 | 2.06 |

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

