# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-20T23:40:13.688368232Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 1 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=0 PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12891 | 128908 | 1.20 | 1.48 | 2.28 | 4.00 | 10.83 | 0 |
| source-50-events | source | 4499 | 224943 | 3.42 | 4.40 | 6.16 | 8.10 | 14.11 | 0 |
| source-200-events | source | 1282 | 256440 | 12.12 | 15.21 | 19.31 | 23.41 | 30.75 | 0 |
| conditional-append | append | 20345 | 20345 | 0.74 | 0.98 | 1.39 | 2.48 | 16.59 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.46 | 0.87 | 2.92 | 4.84 | 7.09 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.45 | 2.54 | 5.48 | 7.78 | 12.73 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.90 | 1.30 | 3.42 | 5.09 | 10.09 | 0 |
| cycle-16-writers | append | 2186 | 2186 | 1.64 | 3.21 | 5.10 | 7.01 | 14.73 | 0 |
| cycle-16-writers | cycle | 2186 | 2186 | 7.16 | 10.18 | 13.31 | 16.67 | 26.45 | 0 |
| cycle-16-writers | source | 2186 | 158366 | 5.36 | 7.98 | 10.58 | 12.99 | 23.23 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 12932.07 | 1.94 | 280184.97 | 56.76 | 1.21 | 1.93 |
| source-50-events | 12.00 | 4539.72 | 1.99 | 472858.41 | 247.26 | 0.56 | 1.14 |
| source-200-events | 12.00 | 1327.97 | 1.99 | 528213.48 | 201.96 | 0.33 | 0.81 |
| conditional-append | 7.00 | 5359.24 | 1.22 | 12169.69 | 1157.62 | 1.60 | 1.72 |
| cycle-at-1500-per-second | 12.00 | 4407.03 | 1.44 | 201799.93 | 337.44 | 0.40 | 0.79 |
| cycle-16-writers | 20.00 | 4014.48 | 1.99 | 325164.59 | 388.69 | 0.58 | 1.02 |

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

