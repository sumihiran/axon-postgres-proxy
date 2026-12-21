# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-20T23:16:41.708109493Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 2 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_IMAGE=axon-postgres-proxy:release PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:release (c43b53bdae0d), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12086 | 120856 | 1.29 | 1.57 | 2.28 | 3.88 | 8.67 | 0 |
| source-50-events | source | 4526 | 226305 | 3.39 | 4.47 | 6.22 | 8.00 | 15.78 | 0 |
| source-200-events | source | 1278 | 255673 | 12.15 | 15.40 | 19.89 | 25.15 | 32.56 | 0 |
| conditional-append | append | 18939 | 18939 | 0.80 | 1.05 | 1.37 | 2.35 | 10.81 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.47 | 0.84 | 2.67 | 4.23 | 6.79 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.46 | 2.44 | 5.24 | 7.45 | 12.12 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94496 | 0.90 | 1.21 | 3.30 | 5.04 | 7.75 | 0 |
| cycle-16-writers | append | 2246 | 2246 | 1.76 | 3.40 | 5.26 | 7.12 | 10.05 | 0 |
| cycle-16-writers | cycle | 2246 | 2246 | 6.96 | 10.04 | 13.11 | 16.21 | 23.60 | 0 |
| cycle-16-writers | source | 2246 | 163593 | 5.02 | 7.68 | 10.29 | 12.89 | 21.44 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 12129.45 | 1.86 | 263322.52 | 57.01 | 1.16 | 1.93 |
| source-50-events | 12.00 | 4571.62 | 1.99 | 476122.14 | 249.37 | 0.57 | 1.32 |
| source-200-events | 12.00 | 1322.03 | 1.99 | 525923.86 | 202.02 | 0.33 | 0.91 |
| conditional-append | 8.00 | 5135.97 | 1.17 | 12051.41 | 1073.87 | 1.56 | 1.79 |
| cycle-at-1500-per-second | 10.00 | 4423.79 | 1.40 | 201656.38 | 338.21 | 0.40 | 0.84 |
| cycle-16-writers | 18.00 | 4072.72 | 1.99 | 340642.79 | 392.12 | 0.60 | 1.15 |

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

