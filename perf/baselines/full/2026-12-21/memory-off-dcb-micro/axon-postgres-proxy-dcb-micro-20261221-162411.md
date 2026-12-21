# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T16:24:11.082815974Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Run | 1 of 3, every scenario on a target started anew with empty storage |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=0 PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 11219 | 112185 | 1.37 | 1.85 | 2.62 | 3.88 | 8.74 | 0 |
| source-50-events | source | 5281 | 264027 | 2.91 | 4.03 | 5.38 | 6.72 | 10.31 | 0 |
| source-200-events | source | 1842 | 368500 | 8.33 | 11.73 | 15.52 | 18.80 | 28.99 | 0 |
| conditional-append | append | 15095 | 15095 | 1.03 | 1.30 | 1.66 | 2.16 | 4.41 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.52 | 0.69 | 1.26 | 2.39 | 4.96 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.57 | 1.87 | 2.86 | 4.52 | 10.41 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.95 | 1.13 | 1.72 | 2.63 | 6.93 | 0 |
| cycle-16-writers | append | 2836 | 2836 | 2.35 | 3.61 | 4.65 | 5.65 | 7.43 | 0 |
| cycle-16-writers | cycle | 2836 | 2836 | 5.47 | 7.75 | 10.13 | 12.28 | 16.88 | 0 |
| cycle-16-writers | source | 2836 | 221375 | 3.04 | 5.00 | 7.14 | 9.17 | 15.30 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 11273.90 | 1.87 | 245359.72 | 56.76 | 1.15 | 3.86 | 1.99 |
| source-50-events | 12.00 | 5287.69 | 2.35 | 549882.03 | 248.27 | 0.74 | 3.84 | 1.49 |
| source-200-events | 12.00 | 1890.55 | 2.65 | 754844.45 | 202.17 | 0.49 | 3.90 | 1.25 |
| conditional-append | 8.00 | 4045.48 | 1.14 | 11520.07 | 855.04 | 1.21 | 2.84 | 1.69 |
| cycle-at-1500-per-second | 8.00 | 4535.86 | 1.43 | 200973.17 | 336.52 | 0.41 | 2.49 | 1.05 |
| cycle-16-writers | 18.00 | 4429.31 | 2.40 | 462039.17 | 425.11 | 0.79 | 3.84 | 1.44 |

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

