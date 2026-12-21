# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T13:46:10.817701079Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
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
| source-10-events | source | 13787 | 137868 | 1.13 | 1.76 | 2.43 | 3.31 | 9.57 | 0 |
| source-50-events | source | 9440 | 471995 | 1.65 | 2.57 | 3.56 | 4.91 | 10.87 | 0 |
| source-200-events | source | 4269 | 853720 | 3.66 | 5.72 | 7.94 | 10.34 | 17.17 | 0 |
| conditional-append | append | 14976 | 14976 | 1.03 | 1.30 | 1.67 | 2.15 | 4.54 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.52 | 0.67 | 0.76 | 1.40 | 13.53 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.25 | 1.45 | 1.59 | 3.27 | 17.33 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.63 | 0.73 | 0.84 | 1.68 | 5.01 | 0 |
| cycle-16-writers | append | 3781 | 3781 | 2.01 | 3.07 | 4.20 | 5.27 | 7.96 | 0 |
| cycle-16-writers | cycle | 3781 | 3781 | 4.00 | 5.94 | 8.37 | 10.52 | 15.62 | 0 |
| cycle-16-writers | source | 3781 | 337436 | 1.91 | 3.46 | 5.47 | 7.41 | 11.00 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 13827.79 | 1.72 | 161121.93 | 56.76 | 1.35 | 3.99 | 2.26 |
| source-50-events | 12.00 | 9490.24 | 1.69 | 510276.83 | 248.47 | 1.30 | 3.99 | 2.30 |
| source-200-events | 12.00 | 4314.90 | 1.53 | 877102.34 | 202.41 | 1.22 | 3.99 | 2.46 |
| conditional-append | 9.00 | 4051.17 | 1.14 | 11482.59 | 845.78 | 1.20 | 2.83 | 1.69 |
| cycle-at-1500-per-second | 6.00 | 4503.52 | 0.94 | 109653.55 | 337.32 | 0.40 | 1.94 | 1.00 |
| cycle-16-writers | 16.00 | 5814.10 | 1.89 | 420202.90 | 487.43 | 1.12 | 3.83 | 1.94 |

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

