# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-21T00:39:01.231589829Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 3 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=1 PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12486 | 124861 | 1.24 | 1.53 | 2.35 | 3.98 | 7.17 | 0 |
| source-50-events | source | 4596 | 229802 | 3.34 | 4.37 | 6.09 | 7.74 | 12.78 | 0 |
| source-200-events | source | 1305 | 260960 | 11.92 | 14.97 | 19.12 | 23.47 | 32.08 | 0 |
| conditional-append | append | 20572 | 20572 | 0.74 | 0.96 | 1.34 | 2.19 | 13.31 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.46 | 0.87 | 2.83 | 5.07 | 14.15 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.45 | 2.58 | 5.54 | 8.70 | 15.36 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.90 | 1.34 | 3.41 | 5.17 | 13.07 | 0 |
| cycle-16-writers | append | 2271 | 2271 | 1.75 | 3.35 | 5.22 | 7.15 | 9.97 | 0 |
| cycle-16-writers | cycle | 2271 | 2271 | 6.86 | 9.96 | 13.05 | 15.86 | 20.48 | 0 |
| cycle-16-writers | source | 2272 | 166360 | 4.96 | 7.63 | 10.19 | 12.39 | 18.27 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 12534.52 | 1.94 | 271845.17 | 56.71 | 1.18 | 1.93 |
| source-50-events | 12.00 | 4630.72 | 1.99 | 482208.79 | 248.09 | 0.58 | 1.25 |
| source-200-events | 12.00 | 1351.79 | 1.99 | 537751.72 | 201.81 | 0.35 | 0.86 |
| conditional-append | 8.00 | 5376.10 | 1.22 | 12140.62 | 1175.43 | 1.62 | 1.74 |
| cycle-at-1500-per-second | 12.00 | 4413.03 | 1.41 | 200917.14 | 335.63 | 0.41 | 0.81 |
| cycle-16-writers | 18.00 | 4045.93 | 1.99 | 342063.69 | 394.18 | 0.60 | 1.09 |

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

