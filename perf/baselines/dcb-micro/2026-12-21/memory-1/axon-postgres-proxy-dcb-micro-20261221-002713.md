# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-21T00:27:13.636433164Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 2 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=1 PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12372 | 123723 | 1.25 | 1.55 | 2.35 | 3.98 | 7.58 | 0 |
| source-50-events | source | 4539 | 226957 | 3.38 | 4.42 | 6.24 | 8.26 | 17.50 | 0 |
| source-200-events | source | 1333 | 266627 | 11.65 | 14.66 | 18.59 | 22.27 | 29.57 | 0 |
| conditional-append | append | 20368 | 20368 | 0.74 | 0.98 | 1.38 | 2.59 | 12.97 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.46 | 0.84 | 2.57 | 4.41 | 6.30 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.43 | 2.46 | 5.28 | 7.39 | 9.37 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94497 | 0.89 | 1.22 | 3.37 | 5.09 | 7.55 | 0 |
| cycle-16-writers | append | 2268 | 2268 | 1.69 | 3.28 | 5.22 | 6.91 | 9.13 | 0 |
| cycle-16-writers | cycle | 2268 | 2268 | 6.88 | 9.97 | 13.08 | 15.74 | 21.20 | 0 |
| cycle-16-writers | source | 2268 | 165831 | 5.01 | 7.70 | 10.26 | 12.46 | 18.85 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 12188.28 | 1.93 | 264571.38 | 56.76 | 1.18 | 1.93 |
| source-50-events | 12.00 | 4513.28 | 1.99 | 470160.97 | 247.92 | 0.58 | 1.23 |
| source-200-events | 12.00 | 1379.55 | 1.99 | 548947.10 | 201.57 | 0.35 | 0.87 |
| conditional-append | 8.00 | 5379.52 | 1.22 | 12142.17 | 1168.27 | 1.61 | 1.72 |
| cycle-at-1500-per-second | 12.00 | 4429.72 | 1.39 | 200896.45 | 335.84 | 0.41 | 0.82 |
| cycle-16-writers | 17.00 | 4108.21 | 1.99 | 343234.28 | 392.66 | 0.60 | 1.09 |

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

