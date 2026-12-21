# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T16:47:48.391519798Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Run | 3 of 3, every scenario on a target started anew with empty storage |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=0 PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 11300 | 113000 | 1.36 | 1.84 | 2.58 | 3.80 | 7.89 | 0 |
| source-50-events | source | 5342 | 267075 | 2.88 | 3.99 | 5.31 | 6.61 | 10.75 | 0 |
| source-200-events | source | 1848 | 369680 | 8.31 | 11.66 | 15.26 | 18.50 | 24.83 | 0 |
| conditional-append | append | 15084 | 15084 | 1.03 | 1.30 | 1.66 | 2.19 | 4.82 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.52 | 0.69 | 1.29 | 2.38 | 11.31 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.59 | 1.89 | 2.92 | 4.50 | 13.91 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.96 | 1.14 | 1.75 | 2.70 | 6.34 | 0 |
| cycle-16-writers | append | 2897 | 2897 | 2.34 | 3.60 | 4.66 | 5.76 | 11.02 | 0 |
| cycle-16-writers | cycle | 2897 | 2897 | 5.36 | 7.59 | 9.89 | 12.20 | 18.40 | 0 |
| cycle-16-writers | source | 2897 | 227020 | 2.94 | 4.83 | 6.82 | 8.88 | 14.86 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 11332.66 | 1.86 | 246595.17 | 56.97 | 1.16 | 3.86 | 1.99 |
| source-50-events | 12.00 | 5390.62 | 2.35 | 560477.14 | 247.65 | 0.75 | 3.84 | 1.49 |
| source-200-events | 12.00 | 1894.34 | 2.63 | 756351.83 | 202.95 | 0.49 | 3.89 | 1.26 |
| conditional-append | 9.00 | 4090.21 | 1.14 | 11561.62 | 845.35 | 1.21 | 2.84 | 1.70 |
| cycle-at-1500-per-second | 8.00 | 4524.10 | 1.44 | 203950.00 | 335.26 | 0.41 | 2.50 | 1.05 |
| cycle-16-writers | 17.00 | 4480.55 | 2.37 | 473285.48 | 426.08 | 0.80 | 3.82 | 1.45 |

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

