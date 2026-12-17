# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.6 in a separate container, default settings |
| Target version | 0.1.0 |
| Nodes | 1 |
| Started | 2026-12-17T22:15:22.1491889Z |
| Profile | baseline (30 s warm-up, 60 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.6 (8bca9649e52d), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f340d77 with uncommitted changes |
| Run | 1 of 3, every scenario on a target started anew with empty storage |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (1827d7a82a42), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 713 | 713 | 1.39 | 1.43 | 1.53 | 2.15 | 3.94 | 0 |
| append-single-16-writers | append | 8830 | 8830 | 2.01 | 2.54 | 2.99 | 3.70 | 6.68 | 0 |
| append-single-64-writers | append | 27654 | 27654 | 2.30 | 2.94 | 3.44 | 4.36 | 12.29 | 0 |
| append-batch-100 | append | 988 | 98800 | 10.62 | 12.51 | 22.89 | 873.98 | 1281.02 | 0 |
| append-aggregate-16-writers | append | 7759 | 7759 | 2.25 | 2.92 | 3.22 | 4.46 | 9.95 | 0 |
| append-large-payload | append | 6187 | 6187 | 2.42 | 3.58 | 4.31 | 5.33 | 7.36 | 0 |
| append-at-1000-per-second | append | 1000 | 1000 | 1.22 | 1.70 | 1.89 | 2.51 | 7.05 | 0 |
| event-sourcing-short-history | append | 2054 | 2054 | 1.82 | 3.43 | 5.29 | 7.16 | 12.60 | 0 |
| event-sourcing-short-history | cycle | 2054 | 2054 | 7.46 | 11.27 | 15.11 | 18.69 | 30.30 | 0 |
| event-sourcing-short-history | load | 2054 | 198474 | 4.72 | 8.12 | 11.47 | 14.49 | 22.75 | 0 |
| event-sourcing-long-history | append | 616 | 616 | 2.19 | 4.63 | 8.26 | 13.26 | 17.42 | 0 |
| event-sourcing-long-history | cycle | 616 | 616 | 25.30 | 34.53 | 44.29 | 52.77 | 62.72 | 0 |
| event-sourcing-long-history | load | 616 | 268128 | 21.89 | 30.77 | 40.29 | 48.80 | 59.58 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 216667 | 918.53 | 934.91 | 942.59 | 942.59 | 942.59 | 0 |
| catch-up-1-subscriber | read-1000 | 218 | 217550 | 4.57 | 5.43 | 5.99 | 7.30 | 11.05 | 0 |
| catch-up-4-subscribers | full-pass | 2 | 430000 | 1832.96 | 1865.73 | 1890.30 | 1896.45 | 1896.45 | 0 |
| catch-up-4-subscribers | read-1000 | 435 | 435200 | 9.10 | 11.26 | 13.28 | 14.85 | 17.33 | 0 |
| live-stream-500-per-second | append | 500 | 500 | 1.52 | 1.91 | 2.02 | 2.54 | 5.10 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000 | 0.36 | 0.40 | 0.52 | 1.31 | 3.27 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000 | 1.61 | 2.21 | 2.63 | 3.28 | 5.36 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000 | 0.45 | 0.61 | 0.85 | 2.03 | 4.37 | 0 |
| tagged-append-16-writers | append | 3470 | 3470 | 1.43 | 2.48 | 3.86 | 5.33 | 10.34 | 0 |
| tagged-append-16-writers | cycle | 3470 | 3470 | 4.40 | 6.55 | 9.13 | 11.72 | 19.10 | 0 |
| tagged-append-16-writers | source | 3470 | 184893 | 2.19 | 3.97 | 6.10 | 8.14 | 16.99 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | load generator CPU (cores, avg) |
| --- | ---: | ---: |
| append-single-1-writer | 4.00 | 0.07 |
| append-single-16-writers | 7.00 | 0.57 |
| append-single-64-writers | 8.00 | 1.48 |
| append-batch-100 | 5.00 | 0.27 |
| append-aggregate-16-writers | 6.00 | 0.52 |
| append-large-payload | 8.00 | 0.49 |
| append-at-1000-per-second | 5.00 | 0.10 |
| event-sourcing-short-history | 17.00 | 0.58 |
| event-sourcing-long-history | 17.00 | 0.35 |
| catch-up-1-subscriber | 5.00 | 0.38 |
| catch-up-4-subscribers | 7.00 | 0.36 |
| live-stream-500-per-second | 5.00 | 0.08 |
| live-stream-2000-per-second | 6.00 | 0.28 |
| tagged-append-16-writers | 17.00 | 0.77 |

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

