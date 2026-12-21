# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-20T23:04:54.137873724Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 1 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_IMAGE=axon-postgres-proxy:release PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:release (c43b53bdae0d), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12088 | 120876 | 1.29 | 1.57 | 2.30 | 3.77 | 7.25 | 0 |
| source-50-events | source | 4537 | 226857 | 3.38 | 4.44 | 6.17 | 7.93 | 14.78 | 0 |
| source-200-events | source | 1271 | 254240 | 12.23 | 15.50 | 19.98 | 24.27 | 33.34 | 0 |
| conditional-append | append | 18985 | 18985 | 0.80 | 1.05 | 1.39 | 2.57 | 16.73 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.50 | 0.94 | 2.94 | 4.75 | 7.28 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.51 | 2.67 | 5.75 | 8.15 | 11.68 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.94 | 1.41 | 3.50 | 5.23 | 8.65 | 0 |
| cycle-16-writers | append | 2234 | 2234 | 1.74 | 3.39 | 5.29 | 7.19 | 10.69 | 0 |
| cycle-16-writers | cycle | 2234 | 2234 | 7.00 | 10.03 | 13.18 | 16.13 | 22.69 | 0 |
| cycle-16-writers | source | 2233 | 161507 | 5.08 | 7.74 | 10.29 | 12.65 | 18.70 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 12132.07 | 1.87 | 263379.83 | 56.85 | 1.16 | 1.94 |
| source-50-events | 12.00 | 4581.79 | 1.99 | 477193.28 | 248.25 | 0.57 | 1.32 |
| source-200-events | 12.00 | 1319.17 | 1.99 | 524693.52 | 202.11 | 0.33 | 0.91 |
| conditional-append | 7.00 | 5089.31 | 1.17 | 12014.48 | 1069.76 | 1.57 | 1.79 |
| cycle-at-1500-per-second | 14.00 | 4399.31 | 1.45 | 200841.79 | 336.90 | 0.41 | 0.85 |
| cycle-16-writers | 20.00 | 4071.90 | 1.99 | 336284.28 | 387.68 | 0.59 | 1.14 |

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

