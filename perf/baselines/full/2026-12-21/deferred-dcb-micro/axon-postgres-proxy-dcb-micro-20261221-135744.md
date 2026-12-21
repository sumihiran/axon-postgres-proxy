# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T13:57:44.649692035Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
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
| source-10-events | source | 13592 | 135922 | 1.14 | 1.79 | 2.46 | 3.37 | 6.96 | 0 |
| source-50-events | source | 9435 | 471762 | 1.65 | 2.57 | 3.54 | 4.83 | 10.07 | 0 |
| source-200-events | source | 4299 | 859853 | 3.63 | 5.67 | 7.85 | 10.21 | 17.36 | 0 |
| conditional-append | append | 15062 | 15062 | 1.03 | 1.30 | 1.66 | 2.24 | 5.01 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.52 | 0.67 | 0.76 | 1.36 | 2.73 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.24 | 1.44 | 1.60 | 2.82 | 5.44 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.63 | 0.72 | 0.83 | 1.62 | 4.36 | 0 |
| cycle-16-writers | append | 3698 | 3698 | 2.06 | 3.12 | 4.18 | 5.24 | 8.58 | 0 |
| cycle-16-writers | cycle | 3698 | 3698 | 4.12 | 6.03 | 8.34 | 10.26 | 14.38 | 0 |
| cycle-16-writers | source | 3698 | 327403 | 1.98 | 3.52 | 5.47 | 7.36 | 11.62 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 13653.52 | 1.74 | 159210.03 | 56.92 | 1.32 | 3.99 | 2.25 |
| source-50-events | 12.00 | 9481.72 | 1.68 | 509834.69 | 247.99 | 1.29 | 3.99 | 2.31 |
| source-200-events | 12.00 | 4346.00 | 1.54 | 883374.69 | 202.54 | 1.22 | 3.99 | 2.46 |
| conditional-append | 7.00 | 4082.45 | 1.14 | 11507.41 | 853.86 | 1.21 | 2.84 | 1.70 |
| cycle-at-1500-per-second | 6.00 | 4547.28 | 0.94 | 111292.79 | 335.67 | 0.40 | 1.92 | 0.99 |
| cycle-16-writers | 19.00 | 5671.86 | 1.91 | 405513.79 | 481.06 | 1.10 | 3.82 | 1.91 |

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

