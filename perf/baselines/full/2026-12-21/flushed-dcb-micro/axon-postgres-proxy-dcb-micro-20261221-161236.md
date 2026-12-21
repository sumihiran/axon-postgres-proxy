# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T16:12:36.88918764Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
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
| source-10-events | source | 13234 | 132339 | 1.16 | 1.60 | 2.31 | 3.51 | 7.15 | 0 |
| source-50-events | source | 9422 | 471093 | 1.65 | 2.58 | 3.56 | 4.79 | 9.50 | 0 |
| source-200-events | source | 4268 | 853620 | 3.66 | 5.73 | 7.96 | 10.18 | 15.02 | 0 |
| conditional-append | append | 10071 | 10071 | 1.37 | 2.72 | 3.13 | 24.46 | 82.81 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.71 | 0.81 | 2.06 | 23.84 | 34.66 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.47 | 1.65 | 3.10 | 26.40 | 35.39 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.68 | 0.77 | 1.02 | 2.50 | 4.27 | 0 |
| cycle-16-writers | append | 3707 | 3707 | 2.55 | 3.58 | 4.75 | 16.80 | 32.13 | 0 |
| cycle-16-writers | cycle | 3707 | 3707 | 4.08 | 5.79 | 7.93 | 19.63 | 33.76 | 0 |
| cycle-16-writers | source | 3707 | 323415 | 1.51 | 2.70 | 4.24 | 5.57 | 7.93 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 13284.38 | 1.68 | 155152.07 | 56.83 | 1.36 | 3.89 | 2.21 |
| source-50-events | 12.00 | 9469.17 | 1.68 | 509165.45 | 247.43 | 1.30 | 3.99 | 2.31 |
| source-200-events | 12.00 | 4315.66 | 1.54 | 877227.90 | 201.94 | 1.23 | 3.99 | 2.45 |
| conditional-append | 6.00 | 2600.83 | 0.81 | 10755.93 | 579.43 | 0.83 | 1.98 | 1.16 |
| cycle-at-1500-per-second | 7.00 | 4519.17 | 1.02 | 111256.34 | 336.93 | 0.43 | 2.06 | 1.05 |
| cycle-16-writers | 15.00 | 5239.00 | 1.75 | 389586.83 | 476.82 | 1.07 | 3.63 | 1.88 |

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

