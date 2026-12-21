# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T15:49:55.636161294Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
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
| source-10-events | source | 13654 | 136539 | 1.14 | 1.78 | 2.45 | 3.40 | 9.21 | 0 |
| source-50-events | source | 9437 | 471845 | 1.65 | 2.57 | 3.55 | 4.82 | 11.25 | 0 |
| source-200-events | source | 4258 | 851687 | 3.67 | 5.73 | 7.93 | 10.28 | 15.34 | 0 |
| conditional-append | append | 10153 | 10153 | 1.34 | 2.69 | 3.15 | 24.25 | 144.13 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.69 | 0.78 | 1.96 | 18.46 | 33.57 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.40 | 1.51 | 3.04 | 22.54 | 34.40 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.62 | 0.71 | 0.92 | 2.20 | 3.83 | 0 |
| cycle-16-writers | append | 3714 | 3714 | 2.51 | 3.54 | 4.66 | 25.34 | 37.18 | 0 |
| cycle-16-writers | cycle | 3714 | 3714 | 4.08 | 5.80 | 7.92 | 26.43 | 38.88 | 0 |
| cycle-16-writers | source | 3714 | 326392 | 1.52 | 2.76 | 4.31 | 5.92 | 10.23 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 13714.24 | 1.74 | 159881.62 | 56.74 | 1.33 | 3.98 | 2.24 |
| source-50-events | 12.00 | 9484.21 | 1.68 | 509954.93 | 248.34 | 1.30 | 3.99 | 2.31 |
| source-200-events | 12.00 | 4306.72 | 1.53 | 875453.48 | 202.31 | 1.21 | 3.99 | 2.46 |
| conditional-append | 7.00 | 2542.03 | 0.80 | 10722.00 | 586.80 | 0.82 | 1.95 | 1.15 |
| cycle-at-1500-per-second | 6.00 | 4520.03 | 0.97 | 108275.86 | 336.54 | 0.40 | 1.96 | 0.99 |
| cycle-16-writers | 15.00 | 5259.90 | 1.78 | 406462.10 | 479.49 | 1.06 | 3.64 | 1.86 |

## Scenarios

### source-10-events

```toml
name = "source-10-events"
kind = "tagged-append"
writers = 16
entities = 5000
history = 10
steps = "source"
payload_bytes = 512
```

### source-50-events

```toml
name = "source-50-events"
kind = "tagged-append"
writers = 16
entities = 5000
history = 50
steps = "source"
payload_bytes = 512
```

### source-200-events

```toml
name = "source-200-events"
kind = "tagged-append"
writers = 16
entities = 1000
history = 200
steps = "source"
payload_bytes = 512
```

### conditional-append

```toml
name = "conditional-append"
kind = "tagged-append"
writers = 16
entities = 5000
history = 0
steps = "append"
payload_bytes = 512
```

### cycle-at-1500-per-second

```toml
name = "cycle-at-1500-per-second"
kind = "tagged-append"
writers = 16
rate = 1500.0
entities = 5000
history = 50
steps = "cycle"
payload_bytes = 512
```

### cycle-16-writers

```toml
name = "cycle-16-writers"
kind = "tagged-append"
writers = 16
entities = 5000
history = 50
steps = "cycle"
payload_bytes = 512
```

