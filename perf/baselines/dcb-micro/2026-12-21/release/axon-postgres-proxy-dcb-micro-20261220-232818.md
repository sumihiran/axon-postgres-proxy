# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-20T23:28:18.587317778Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 3 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_IMAGE=axon-postgres-proxy:release PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:release (c43b53bdae0d), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12090 | 120901 | 1.29 | 1.57 | 2.29 | 3.82 | 6.88 | 0 |
| source-50-events | source | 4580 | 229015 | 3.35 | 4.39 | 6.13 | 8.48 | 19.55 | 0 |
| source-200-events | source | 1321 | 264113 | 11.80 | 14.77 | 18.54 | 22.62 | 28.91 | 0 |
| conditional-append | append | 18959 | 18959 | 0.80 | 1.06 | 1.38 | 2.40 | 22.99 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.48 | 0.87 | 2.90 | 4.88 | 8.18 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.50 | 2.55 | 5.52 | 8.16 | 13.46 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.93 | 1.33 | 3.44 | 5.03 | 8.41 | 0 |
| cycle-16-writers | append | 2205 | 2205 | 1.74 | 3.33 | 5.26 | 7.32 | 11.65 | 0 |
| cycle-16-writers | cycle | 2205 | 2205 | 7.07 | 10.19 | 13.34 | 16.06 | 26.73 | 0 |
| cycle-16-writers | source | 2205 | 160211 | 5.18 | 7.87 | 10.54 | 12.78 | 21.61 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 12130.28 | 1.86 | 263335.14 | 56.94 | 1.15 | 1.94 |
| source-50-events | 12.00 | 4645.72 | 1.99 | 483762.45 | 247.78 | 0.58 | 1.32 |
| source-200-events | 12.00 | 1368.24 | 1.99 | 544421.59 | 202.51 | 0.34 | 0.95 |
| conditional-append | 9.00 | 5240.24 | 1.16 | 12094.52 | 1080.44 | 1.56 | 1.79 |
| cycle-at-1500-per-second | 10.00 | 4411.14 | 1.43 | 200964.72 | 336.77 | 0.41 | 0.84 |
| cycle-16-writers | 18.00 | 4035.69 | 1.99 | 333782.34 | 391.29 | 0.59 | 1.12 |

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

