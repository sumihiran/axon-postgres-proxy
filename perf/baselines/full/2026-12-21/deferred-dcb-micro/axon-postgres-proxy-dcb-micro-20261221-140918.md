# Performance baseline: axon-postgres-proxy

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Nodes | 1 |
| Started | 2026-12-21T14:09:18.89757265Z |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Run | 3 of 3, every scenario on a target started anew with empty storage |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when an operation was due, so they include any time it waited behind earlier ones.

| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 13582 | 135822 | 1.14 | 1.79 | 2.48 | 3.46 | 7.00 | 0 |
| source-50-events | source | 9443 | 472153 | 1.65 | 2.56 | 3.55 | 4.83 | 10.92 | 0 |
| source-200-events | source | 4297 | 859307 | 3.63 | 5.68 | 7.89 | 10.33 | 15.57 | 0 |
| conditional-append | append | 15155 | 15155 | 1.02 | 1.29 | 1.65 | 2.12 | 5.71 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500 | 0.51 | 0.65 | 0.76 | 1.43 | 3.18 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500 | 1.22 | 1.42 | 1.64 | 2.88 | 5.41 | 0 |
| cycle-at-1500-per-second | source | 1500 | 94501 | 0.63 | 0.72 | 0.86 | 1.57 | 4.53 | 0 |
| cycle-16-writers | append | 3738 | 3738 | 2.03 | 3.08 | 4.19 | 5.32 | 8.06 | 0 |
| cycle-16-writers | cycle | 3738 | 3738 | 4.08 | 5.96 | 8.32 | 10.42 | 18.50 | 0 |
| cycle-16-writers | source | 3738 | 333019 | 1.95 | 3.51 | 5.47 | 7.40 | 10.54 | 0 |

## Resource use while measuring

| Scenario | axon-postgres-proxy connections in use (max) | database commits (per s, avg) | database container CPU (cores, avg) | database rows read (per s, avg) | database size (MiB, max) | load generator CPU (cores, avg) | shared container CPU (cores, avg) | target container CPU (cores, avg) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | 12.00 | 13621.90 | 1.74 | 158860.34 | 56.83 | 1.34 | 3.99 | 2.25 |
| source-50-events | 12.00 | 9496.24 | 1.68 | 510598.76 | 248.08 | 1.29 | 3.99 | 2.31 |
| source-200-events | 12.00 | 4343.52 | 1.54 | 882887.00 | 201.97 | 1.22 | 3.99 | 2.45 |
| conditional-append | 10.00 | 4087.93 | 1.14 | 11565.31 | 859.22 | 1.22 | 2.83 | 1.69 |
| cycle-at-1500-per-second | 7.00 | 4548.00 | 0.94 | 108671.55 | 337.19 | 0.40 | 1.93 | 0.98 |
| cycle-16-writers | 19.00 | 5680.69 | 1.91 | 422303.76 | 487.01 | 1.11 | 3.83 | 1.92 |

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

