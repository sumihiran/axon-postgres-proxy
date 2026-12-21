# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T16:36:05.027785292Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Run | 2 of 3, every scenario on a target started anew with empty storage |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=0 PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 11243 | 112426 | 1.36 | 1.85 | 2.61 | 3.77 | 6.81 | 0 |
| source-50-events | source | 5279 | 263927 | 2.91 | 4.05 | 5.38 | 6.75 | 10.04 | 0 |
| source-200-events | source | 1846 | 369220 | 8.31 | 11.72 | 15.40 | 18.94 | 24.59 | 0 |
| conditional-append | append | 15008 | 15008 | 1.03 | 1.30 | 1.67 | 2.18 | 4.36 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.52 | 0.70 | 1.28 | 2.34 | 3.79 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.59 | 1.88 | 2.88 | 4.35 | 6.96 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.96 | 1.13 | 1.72 | 2.62 | 4.74 | 0 |
| cycle-16-writers | append | 2845 | 2845 | 2.37 | 3.64 | 4.71 | 5.69 | 8.36 | 0 |
| cycle-16-writers | cycle | 2845 | 2845 | 5.45 | 7.76 | 10.07 | 12.32 | 16.48 | 0 |
| cycle-16-writers | source | 2845 | 221815 | 3.01 | 4.95 | 7.07 | 9.16 | 12.93 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 11172.86 | 1.87 | 243239.83 | 56.83 | 1.14 | 3.86 | 1.99 |
| source-50-events | 12.00 | 5309.24 | 2.37 | 552073.62 | 248.20 | 0.74 | 3.85 | 1.47 |
| source-200-events | 12.00 | 1893.48 | 2.65 | 756125.00 | 202.28 | 0.49 | 3.89 | 1.25 |
| conditional-append | 9.00 | 4051.14 | 1.14 | 11701.62 | 843.86 | 1.20 | 2.83 | 1.69 |
| cycle-at-1500-per-second | 7.00 | 4534.79 | 1.44 | 200902.24 | 336.56 | 0.41 | 2.49 | 1.05 |
| cycle-16-writers | 17.00 | 4430.86 | 2.40 | 460173.14 | 422.49 | 0.79 | 3.83 | 1.43 |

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

