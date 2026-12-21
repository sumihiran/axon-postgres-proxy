# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Nodes | 1 |
| Started | 2026-12-21T01:02:15.625463647Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Run | 2 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 14079 | 140792 | 1.12 | 1.35 | 1.70 | 2.82 | 20.72 | 0 |
| source-50-events | source | 8766 | 438278 | 1.81 | 2.19 | 2.64 | 3.66 | 13.61 | 0 |
| source-200-events | source | 3615 | 722973 | 4.42 | 5.30 | 6.39 | 7.56 | 82.88 | 0 |
| conditional-append | append | 20227 | 20227 | 0.75 | 0.96 | 1.38 | 2.34 | 14.58 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.40 | 0.53 | 1.18 | 2.73 | 4.57 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.02 | 1.30 | 2.42 | 4.15 | 7.50 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94499 | 0.54 | 0.66 | 1.24 | 2.47 | 4.25 | 0 |
| cycle-16-writers | append | 3448 | 3448 | 1.92 | 3.22 | 4.93 | 6.59 | 9.92 | 0 |
| cycle-16-writers | cycle | 3448 | 3448 | 4.10 | 7.30 | 11.19 | 14.81 | 21.68 | 0 |
| cycle-16-writers | source | 3447 | 310085 | 2.04 | 4.82 | 8.38 | 11.62 | 18.08 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 14129.38 | 1.51 | 164447.28 | 56.73 | 1.34 | 1.97 |
| source-50-events | 12.00 | 8813.66 | 1.33 | 474434.17 | 247.86 | 1.10 | 1.98 |
| source-200-events | 12.00 | 3659.93 | 1.13 | 744130.07 | 202.08 | 0.93 | 1.99 |
| conditional-append | 6.00 | 5156.52 | 1.22 | 12059.14 | 1155.06 | 1.60 | 1.71 |
| cycle-at-1500-per-second | 10.00 | 4530.52 | 0.89 | 108630.76 | 337.63 | 0.38 | 0.73 |
| cycle-16-writers | 18.00 | 5340.17 | 1.91 | 400964.10 | 488.96 | 1.03 | 1.58 |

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

