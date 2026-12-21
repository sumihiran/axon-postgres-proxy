# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-21T00:15:25.822354973Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 1 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=1 PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12305 | 123046 | 1.25 | 1.58 | 2.41 | 4.12 | 8.83 | 0 |
| source-50-events | source | 4516 | 225818 | 3.40 | 4.44 | 6.17 | 7.97 | 13.38 | 0 |
| source-200-events | source | 1328 | 265633 | 11.68 | 14.78 | 18.57 | 22.72 | 30.40 | 0 |
| conditional-append | append | 20153 | 20153 | 0.76 | 0.97 | 1.39 | 2.44 | 15.37 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.45 | 0.82 | 2.67 | 4.31 | 6.83 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.42 | 2.47 | 5.41 | 7.82 | 12.62 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.89 | 1.25 | 3.40 | 5.50 | 11.25 | 0 |
| cycle-16-writers | append | 2226 | 2226 | 1.65 | 3.23 | 5.17 | 6.79 | 22.59 | 0 |
| cycle-16-writers | cycle | 2226 | 2226 | 7.02 | 10.06 | 13.20 | 16.13 | 32.03 | 0 |
| cycle-16-writers | source | 2226 | 162128 | 5.20 | 7.84 | 10.41 | 12.97 | 30.75 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 12351.83 | 1.96 | 268004.14 | 56.64 | 1.18 | 1.92 |
| source-50-events | 12.00 | 4561.52 | 1.99 | 475072.07 | 247.10 | 0.58 | 1.23 |
| source-200-events | 12.00 | 1374.62 | 1.99 | 546996.17 | 201.55 | 0.35 | 0.87 |
| conditional-append | 7.00 | 5180.52 | 1.23 | 12050.97 | 1154.77 | 1.60 | 1.70 |
| cycle-at-1500-per-second | 10.00 | 4420.79 | 1.37 | 201876.76 | 337.16 | 0.41 | 0.82 |
| cycle-16-writers | 18.00 | 4118.17 | 1.99 | 336807.17 | 391.16 | 0.59 | 1.07 |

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

