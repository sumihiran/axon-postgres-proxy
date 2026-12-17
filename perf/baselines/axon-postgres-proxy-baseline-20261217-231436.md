# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.6 in a separate container, default settings |
| Target version | 0.1.0 |
| Nodes | 1 |
| Started | 2026-12-17T23:14:36.764607329Z |
| Profile | baseline (30 s warm-up, 60 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.6 (8bca9649e52d), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f340d77 with uncommitted changes |
| Run | 3 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (1827d7a82a42), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 716 | 716 | 1.39 | 1.42 | 1.53 | 2.15 | 4.82 | 0 |
| append-single-16-writers | append | 8938 | 8938 | 2.00 | 2.59 | 3.01 | 3.73 | 6.63 | 0 |
| append-single-64-writers | append | 27809 | 27809 | 2.29 | 2.92 | 3.42 | 4.26 | 13.61 | 0 |
| append-batch-100 | append | 1019 | 101947 | 10.73 | 12.36 | 20.48 | 877.05 | 2390.01 | 0 |
| append-aggregate-16-writers | append | 7886 | 7886 | 2.21 | 2.95 | 3.21 | 4.28 | 11.60 | 0 |
| append-large-payload | append | 6168 | 6168 | 2.44 | 3.59 | 4.31 | 5.63 | 8.62 | 0 |
| append-at-1000-per-second | append | 1000 | 1000 | 1.87 | 2.36 | 2.58 | 3.25 | 8.89 | 0 |
| event-sourcing-short-history | append | 2071 | 2071 | 1.84 | 3.48 | 5.31 | 6.82 | 11.96 | 0 |
| event-sourcing-short-history | cycle | 2071 | 2071 | 7.43 | 11.18 | 14.90 | 18.18 | 26.18 | 0 |
| event-sourcing-short-history | load | 2071 | 200834 | 4.66 | 7.98 | 11.27 | 14.32 | 21.44 | 0 |
| event-sourcing-long-history | append | 613 | 613 | 2.16 | 4.51 | 8.05 | 11.87 | 16.99 | 0 |
| event-sourcing-long-history | cycle | 613 | 613 | 25.55 | 34.62 | 43.97 | 52.64 | 61.50 | 0 |
| event-sourcing-long-history | load | 612 | 266638 | 22.18 | 30.94 | 39.94 | 48.38 | 57.31 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 220000 | 897.53 | 916.48 | 922.62 | 922.62 | 922.62 | 0 |
| catch-up-1-subscriber | read-1000 | 222 | 222267 | 4.46 | 5.35 | 5.75 | 6.84 | 11.97 | 0 |
| catch-up-4-subscribers | full-pass | 2 | 430000 | 1830.91 | 1863.68 | 1882.11 | 1899.52 | 1899.52 | 0 |
| catch-up-4-subscribers | read-1000 | 436 | 436200 | 9.10 | 11.18 | 13.23 | 14.92 | 19.49 | 0 |
| live-stream-500-per-second | append | 500 | 500 | 1.04 | 1.45 | 1.56 | 2.05 | 6.08 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000 | 0.36 | 0.40 | 0.51 | 1.20 | 5.77 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000 | 1.58 | 2.19 | 2.63 | 3.36 | 7.93 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000 | 0.44 | 0.62 | 0.88 | 2.14 | 7.13 | 0 |
| tagged-append-16-writers | append | 3472 | 3472 | 1.43 | 2.48 | 3.79 | 5.20 | 8.93 | 0 |
| tagged-append-16-writers | cycle | 3472 | 3472 | 4.42 | 6.53 | 9.06 | 11.63 | 18.57 | 0 |
| tagged-append-16-writers | source | 3472 | 185263 | 2.21 | 3.99 | 6.12 | 8.25 | 15.56 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | load generator CPU (cores, avg) |
| --- | ---: | ---: |
| append-single-1-writer | 4.00 | 0.07 |
| append-single-16-writers | 7.00 | 0.57 |
| append-single-64-writers | 7.00 | 1.47 |
| append-batch-100 | 5.00 | 0.27 |
| append-aggregate-16-writers | 7.00 | 0.52 |
| append-large-payload | 6.00 | 0.48 |
| append-at-1000-per-second | 5.00 | 0.10 |
| event-sourcing-short-history | 18.00 | 0.58 |
| event-sourcing-long-history | 17.00 | 0.35 |
| catch-up-1-subscriber | 5.00 | 0.38 |
| catch-up-4-subscribers | 8.00 | 0.36 |
| live-stream-500-per-second | 4.00 | 0.08 |
| live-stream-2000-per-second | 5.00 | 0.27 |
| tagged-append-16-writers | 18.00 | 0.76 |

## Scenarios

### append-single-1-writer

```toml
name = "append-single-1-writer"
kind = "append"
writers = 1
batch = 1
payload_bytes = 512
aggregates = false
```

### append-single-16-writers

```toml
name = "append-single-16-writers"
kind = "append"
writers = 16
batch = 1
payload_bytes = 512
aggregates = false
```

### append-single-64-writers

```toml
name = "append-single-64-writers"
kind = "append"
writers = 64
batch = 1
payload_bytes = 512
aggregates = false
```

### append-batch-100

```toml
name = "append-batch-100"
kind = "append"
writers = 16
batch = 100
payload_bytes = 512
aggregates = false
```

### append-aggregate-16-writers

```toml
name = "append-aggregate-16-writers"
kind = "append"
writers = 16
batch = 1
payload_bytes = 512
aggregates = true
```

### append-large-payload

```toml
name = "append-large-payload"
kind = "append"
writers = 16
batch = 1
payload_bytes = 16384
aggregates = false
```

### append-at-1000-per-second

```toml
name = "append-at-1000-per-second"
kind = "append"
writers = 32
rate = 1000.0
batch = 1
payload_bytes = 512
aggregates = false
```

### event-sourcing-short-history

```toml
name = "event-sourcing-short-history"
kind = "event-sourcing"
writers = 16
aggregates = 2000
history = 10
payload_bytes = 512
```

### event-sourcing-long-history

```toml
name = "event-sourcing-long-history"
kind = "event-sourcing"
writers = 16
aggregates = 200
history = 200
payload_bytes = 512
```

### catch-up-1-subscriber

```toml
name = "catch-up-1-subscriber"
kind = "catch-up"
events = 200000
subscribers = 1
permits = 5000
payload_bytes = 512
```

### catch-up-4-subscribers

```toml
name = "catch-up-4-subscribers"
kind = "catch-up"
events = 200000
subscribers = 4
permits = 5000
payload_bytes = 512
```

### live-stream-500-per-second

```toml
name = "live-stream-500-per-second"
kind = "live-stream"
writers = 8
rate = 500.0
subscribers = 4
payload_bytes = 512
```

### live-stream-2000-per-second

```toml
name = "live-stream-2000-per-second"
kind = "live-stream"
writers = 32
rate = 2000.0
subscribers = 4
payload_bytes = 512
```

### tagged-append-16-writers

```toml
name = "tagged-append-16-writers"
kind = "tagged-append"
writers = 16
entities = 5000
payload_bytes = 512
```

