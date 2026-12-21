# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-21T00:03:48.87338239Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 3 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=0 PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12912 | 129125 | 1.19 | 1.47 | 2.29 | 4.06 | 9.81 | 0 |
| source-50-events | source | 4524 | 226193 | 3.40 | 4.41 | 6.15 | 7.74 | 12.04 | 0 |
| source-200-events | source | 1263 | 252607 | 12.29 | 15.50 | 19.79 | 23.49 | 28.54 | 0 |
| conditional-append | append | 20447 | 20447 | 0.74 | 0.96 | 1.36 | 2.62 | 20.70 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.50 | 1.03 | 3.01 | 4.68 | 8.94 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.53 | 2.80 | 5.88 | 8.41 | 11.90 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94496 | 0.94 | 1.43 | 3.66 | 5.63 | 8.56 | 0 |
| cycle-16-writers | append | 2166 | 2166 | 1.71 | 3.33 | 5.33 | 7.32 | 10.70 | 0 |
| cycle-16-writers | cycle | 2166 | 2166 | 7.22 | 10.30 | 13.43 | 16.23 | 24.35 | 0 |
| cycle-16-writers | source | 2166 | 155970 | 5.36 | 8.00 | 10.49 | 12.81 | 22.43 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 12952.03 | 1.95 | 280609.28 | 56.65 | 1.23 | 1.92 |
| source-50-events | 12.00 | 4563.76 | 1.99 | 475321.79 | 247.18 | 0.57 | 1.16 |
| source-200-events | 12.00 | 1301.31 | 1.99 | 517581.72 | 201.65 | 0.33 | 0.80 |
| conditional-append | 7.00 | 5332.14 | 1.22 | 12132.52 | 1161.94 | 1.62 | 1.73 |
| cycle-at-1500-per-second | 10.00 | 4376.86 | 1.49 | 201276.34 | 337.53 | 0.42 | 0.81 |
| cycle-16-writers | 18.00 | 3943.66 | 1.99 | 325483.21 | 386.44 | 0.59 | 1.02 |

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

