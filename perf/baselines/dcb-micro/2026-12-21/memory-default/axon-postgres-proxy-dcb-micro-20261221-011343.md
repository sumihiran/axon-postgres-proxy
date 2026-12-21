# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-21T01:13:43.463059113Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 3 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 14028 | 140282 | 1.13 | 1.36 | 1.74 | 2.89 | 9.42 | 0 |
| source-50-events | source | 8760 | 438017 | 1.82 | 2.19 | 2.64 | 3.62 | 9.94 | 0 |
| source-200-events | source | 3617 | 723353 | 4.42 | 5.30 | 6.36 | 7.48 | 10.34 | 0 |
| conditional-append | append | 20431 | 20431 | 0.74 | 0.97 | 1.35 | 2.38 | 15.31 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.38 | 0.49 | 1.37 | 3.14 | 6.29 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.00 | 1.23 | 2.59 | 4.42 | 7.54 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94499 | 0.54 | 0.64 | 1.29 | 2.57 | 4.32 | 0 |
| cycle-16-writers | append | 3552 | 3552 | 1.89 | 3.09 | 4.74 | 6.47 | 9.41 | 0 |
| cycle-16-writers | cycle | 3552 | 3552 | 3.99 | 7.00 | 10.95 | 14.49 | 19.20 | 0 |
| cycle-16-writers | source | 3552 | 320154 | 1.97 | 4.63 | 8.38 | 11.57 | 16.21 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 14078.31 | 1.54 | 163886.14 | 56.63 | 1.33 | 1.97 |
| source-50-events | 12.00 | 8807.45 | 1.30 | 474105.55 | 247.27 | 1.10 | 1.98 |
| source-200-events | 12.00 | 3663.79 | 1.12 | 744909.86 | 201.85 | 0.93 | 1.99 |
| conditional-append | 7.00 | 5322.34 | 1.23 | 12131.90 | 1161.29 | 1.61 | 1.73 |
| cycle-at-1500-per-second | 6.00 | 4526.79 | 0.87 | 108194.62 | 335.38 | 0.38 | 0.73 |
| cycle-16-writers | 16.00 | 5643.00 | 1.89 | 416220.93 | 489.95 | 1.04 | 1.62 |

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

