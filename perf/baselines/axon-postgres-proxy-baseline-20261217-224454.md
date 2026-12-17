# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.6 in a separate container, default settings |
| Target version | 0.1.0 |
| Nodes | 1 |
| Started | 2026-12-17T22:44:54.465780823Z |
| Profile | baseline (30 s warm-up, 60 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.6 (8bca9649e52d), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f340d77 with uncommitted changes |
| Run | 2 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (1827d7a82a42), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 715 | 715 | 1.39 | 1.43 | 1.53 | 2.19 | 4.75 | 0 |
| append-single-16-writers | append | 8906 | 8906 | 2.00 | 2.53 | 2.98 | 3.70 | 7.57 | 0 |
| append-single-64-writers | append | 27782 | 27782 | 2.29 | 2.92 | 3.45 | 4.29 | 6.91 | 0 |
| append-batch-100 | append | 1061 | 106087 | 10.51 | 11.89 | 21.98 | 885.76 | 1098.75 | 0 |
| append-aggregate-16-writers | append | 7987 | 7987 | 2.19 | 2.93 | 3.23 | 4.38 | 9.44 | 0 |
| append-large-payload | append | 6191 | 6191 | 2.43 | 3.58 | 4.28 | 5.42 | 7.53 | 0 |
| append-at-1000-per-second | append | 1000 | 1000 | 1.86 | 2.37 | 2.59 | 3.21 | 5.80 | 0 |
| event-sourcing-short-history | append | 2045 | 2045 | 1.84 | 3.45 | 5.39 | 7.62 | 15.39 | 0 |
| event-sourcing-short-history | cycle | 2045 | 2045 | 7.51 | 11.38 | 15.26 | 18.85 | 35.81 | 0 |
| event-sourcing-short-history | load | 2045 | 197612 | 4.73 | 8.20 | 11.57 | 14.68 | 27.21 | 0 |
| event-sourcing-long-history | append | 613 | 613 | 2.15 | 4.56 | 8.55 | 13.52 | 19.79 | 0 |
| event-sourcing-long-history | cycle | 613 | 613 | 25.42 | 34.78 | 44.67 | 52.19 | 67.20 | 0 |
| event-sourcing-long-history | load | 613 | 266846 | 22.06 | 31.04 | 40.61 | 48.35 | 65.66 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 203333 | 974.85 | 987.65 | 994.82 | 994.82 | 994.82 | 0 |
| catch-up-1-subscriber | read-1000 | 205 | 204733 | 4.97 | 5.59 | 6.35 | 7.31 | 10.98 | 0 |
| catch-up-4-subscribers | full-pass | 2 | 433333 | 1858.56 | 1889.28 | 1911.81 | 1915.90 | 1915.90 | 0 |
| catch-up-4-subscribers | read-1000 | 431 | 430633 | 9.21 | 11.38 | 13.41 | 14.97 | 17.33 | 0 |
| live-stream-500-per-second | append | 500 | 500 | 1.63 | 2.02 | 2.15 | 2.67 | 4.55 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000 | 0.36 | 0.41 | 0.52 | 1.29 | 2.86 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000 | 1.27 | 1.88 | 2.31 | 3.03 | 5.99 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000 | 0.44 | 0.62 | 0.89 | 2.07 | 4.65 | 0 |
| tagged-append-16-writers | append | 3478 | 3478 | 1.43 | 2.49 | 3.79 | 5.27 | 14.15 | 0 |
| tagged-append-16-writers | cycle | 3478 | 3478 | 4.39 | 6.55 | 9.08 | 11.65 | 19.98 | 0 |
| tagged-append-16-writers | source | 3478 | 185889 | 2.19 | 4.00 | 6.11 | 8.24 | 14.86 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | load generator CPU (cores, avg) |
| --- | ---: | ---: |
| append-single-1-writer | 5.00 | 0.07 |
| append-single-16-writers | 6.00 | 0.56 |
| append-single-64-writers | 8.00 | 1.49 |
| append-batch-100 | 5.00 | 0.28 |
| append-aggregate-16-writers | 6.00 | 0.52 |
| append-large-payload | 6.00 | 0.49 |
| append-at-1000-per-second | 5.00 | 0.10 |
| event-sourcing-short-history | 17.00 | 0.58 |
| event-sourcing-long-history | 18.00 | 0.35 |
| catch-up-1-subscriber | 5.00 | 0.36 |
| catch-up-4-subscribers | 7.00 | 0.36 |
| live-stream-500-per-second | 6.00 | 0.08 |
| live-stream-2000-per-second | 7.00 | 0.27 |
| tagged-append-16-writers | 18.00 | 0.77 |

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

