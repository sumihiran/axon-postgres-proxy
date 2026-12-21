# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-21T00:50:47.669066836Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 1 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 13955 | 139554 | 1.13 | 1.37 | 1.74 | 2.82 | 11.89 | 0 |
| source-50-events | source | 8695 | 434755 | 1.83 | 2.21 | 2.65 | 3.67 | 6.25 | 0 |
| source-200-events | source | 3637 | 727440 | 4.39 | 5.28 | 6.35 | 7.47 | 10.45 | 0 |
| conditional-append | append | 20333 | 20333 | 0.74 | 0.98 | 1.38 | 2.46 | 12.32 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.39 | 0.52 | 1.32 | 2.58 | 6.24 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.01 | 1.28 | 2.52 | 4.21 | 6.98 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94499 | 0.55 | 0.66 | 1.34 | 2.47 | 4.19 | 0 |
| cycle-16-writers | append | 3539 | 3539 | 1.86 | 3.05 | 4.74 | 6.71 | 10.19 | 0 |
| cycle-16-writers | cycle | 3539 | 3539 | 3.92 | 7.24 | 11.12 | 14.82 | 19.76 | 0 |
| cycle-16-writers | source | 3539 | 319759 | 1.96 | 4.85 | 8.52 | 11.67 | 18.21 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 14011.62 | 1.50 | 163147.07 | 56.89 | 1.33 | 1.97 |
| source-50-events | 12.00 | 8738.86 | 1.29 | 470445.83 | 247.20 | 1.10 | 1.99 |
| source-200-events | 12.00 | 3683.83 | 1.15 | 748946.62 | 201.47 | 0.94 | 1.99 |
| conditional-append | 7.00 | 5360.97 | 1.23 | 12145.97 | 1148.70 | 1.61 | 1.71 |
| cycle-at-1500-per-second | 7.00 | 4522.48 | 0.88 | 107978.17 | 335.91 | 0.38 | 0.73 |
| cycle-16-writers | 18.00 | 5615.66 | 1.89 | 410996.93 | 489.90 | 1.04 | 1.61 |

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

