# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-20T23:52:11.23556511Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 2 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=0 PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12771 | 127714 | 1.21 | 1.50 | 2.30 | 3.96 | 9.04 | 0 |
| source-50-events | source | 4474 | 223708 | 3.44 | 4.43 | 6.21 | 8.09 | 15.94 | 0 |
| source-200-events | source | 1290 | 258000 | 12.05 | 15.18 | 19.42 | 23.70 | 33.28 | 0 |
| conditional-append | append | 20374 | 20374 | 0.74 | 0.98 | 1.37 | 2.29 | 16.61 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.46 | 0.85 | 2.81 | 5.38 | 14.93 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.44 | 2.53 | 5.47 | 9.35 | 18.73 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.89 | 1.30 | 3.37 | 5.19 | 14.36 | 0 |
| cycle-16-writers | append | 2118 | 2118 | 1.69 | 3.36 | 5.48 | 7.26 | 10.18 | 0 |
| cycle-16-writers | cycle | 2118 | 2118 | 7.38 | 10.53 | 13.85 | 16.64 | 23.60 | 0 |
| cycle-16-writers | source | 2118 | 151891 | 5.52 | 8.22 | 10.84 | 13.21 | 20.48 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 12799.76 | 1.95 | 277404.21 | 56.60 | 1.23 | 1.92 |
| source-50-events | 12.00 | 4530.52 | 1.99 | 471912.07 | 247.69 | 0.56 | 1.14 |
| source-200-events | 12.00 | 1336.41 | 1.99 | 531615.93 | 202.01 | 0.33 | 0.81 |
| conditional-append | 7.00 | 5380.59 | 1.22 | 12151.17 | 1159.90 | 1.62 | 1.72 |
| cycle-at-1500-per-second | 11.00 | 4408.59 | 1.43 | 200942.14 | 335.94 | 0.41 | 0.79 |
| cycle-16-writers | 18.00 | 3954.90 | 2.00 | 318154.79 | 382.36 | 0.57 | 1.01 |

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

