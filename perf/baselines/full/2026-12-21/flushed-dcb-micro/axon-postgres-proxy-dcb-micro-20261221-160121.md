# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T16:01:21.542409191Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Run | 2 of 3, every scenario on a target started anew with empty storage |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=flushed PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 13754 | 137544 | 1.13 | 1.76 | 2.43 | 3.36 | 8.34 | 0 |
| source-50-events | source | 9416 | 470812 | 1.65 | 2.58 | 3.57 | 4.90 | 12.54 | 0 |
| source-200-events | source | 4295 | 859047 | 3.63 | 5.68 | 7.84 | 10.13 | 14.78 | 0 |
| conditional-append | append | 10151 | 10151 | 1.36 | 2.73 | 3.11 | 24.27 | 84.73 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.69 | 0.79 | 2.05 | 23.92 | 34.53 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.43 | 1.53 | 3.08 | 25.65 | 35.23 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94499 | 0.63 | 0.73 | 0.97 | 2.38 | 4.33 | 0 |
| cycle-16-writers | append | 3736 | 3736 | 2.52 | 3.52 | 4.65 | 16.73 | 38.46 | 0 |
| cycle-16-writers | cycle | 3736 | 3736 | 4.05 | 5.74 | 7.85 | 17.65 | 41.92 | 0 |
| cycle-16-writers | source | 3736 | 327529 | 1.51 | 2.71 | 4.24 | 5.58 | 7.78 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 13808.24 | 1.73 | 160914.48 | 56.80 | 1.34 | 3.99 | 2.26 |
| source-50-events | 12.00 | 9462.48 | 1.67 | 508806.69 | 247.58 | 1.29 | 3.99 | 2.32 |
| source-200-events | 12.00 | 4303.59 | 1.54 | 874797.17 | 202.59 | 1.22 | 3.99 | 2.45 |
| conditional-append | 6.00 | 2542.86 | 0.81 | 10727.76 | 583.37 | 0.83 | 1.98 | 1.17 |
| cycle-at-1500-per-second | 8.00 | 4517.55 | 0.99 | 111139.24 | 335.51 | 0.41 | 1.99 | 1.00 |
| cycle-16-writers | 16.00 | 5282.28 | 1.76 | 397900.45 | 478.10 | 1.06 | 3.64 | 1.88 |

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

