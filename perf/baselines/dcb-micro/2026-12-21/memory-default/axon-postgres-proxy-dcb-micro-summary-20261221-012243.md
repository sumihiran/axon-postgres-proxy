# Performance summary: axon-postgres-proxy, 3 runs

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.1 |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.1, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f272f31 with uncommitted changes |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Runs:

- `axon-postgres-proxy-dcb-micro-20261221-005047.json`, started 2026-12-21T00:50:47.669066836Z
- `axon-postgres-proxy-dcb-micro-20261221-010215.json`, started 2026-12-21T01:02:15.625463647Z
- `axon-postgres-proxy-dcb-micro-20261221-011343.json`, started 2026-12-21T01:13:43.463059113Z

Every figure is the median over the runs; ranges are the lowest and the highest run. Spread is that range of ops/s as a percentage of the median: a difference between two targets that is smaller than their spreads is not a finding. Latencies are in milliseconds; max is the worst of all runs.

| Scenario | Operation | ops/s | ops/s range | spread | units/s | p50 | p99 | p99 range | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 14028 | 13955–14079 | 0.9% | 140282 | 1.13 | 1.74 | 1.70–1.74 | 20.72 | 0 |
| source-50-events | source | 8760 | 8695–8766 | 0.8% | 438017 | 1.82 | 2.64 | 2.64–2.65 | 13.61 | 0 |
| source-200-events | source | 3617 | 3615–3637 | 0.6% | 723353 | 4.42 | 6.36 | 6.35–6.39 | 82.88 | 0 |
| conditional-append | append | 20333 | 20227–20431 | 1.0% | 20333 | 0.74 | 1.38 | 1.35–1.38 | 15.31 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500–1500 | 0.0% | 1500 | 0.39 | 1.32 | 1.18–1.37 | 6.29 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500–1500 | 0.0% | 1500 | 1.01 | 2.52 | 2.42–2.59 | 7.54 | 0 |
| cycle-at-1500-per-second | source | 1500 | 1500–1500 | 0.0% | 94499 | 0.54 | 1.29 | 1.24–1.34 | 4.32 | 0 |
| cycle-16-writers | append | 3539 | 3448–3552 | 2.9% | 3539 | 1.89 | 4.74 | 4.74–4.93 | 10.19 | 0 |
| cycle-16-writers | cycle | 3539 | 3448–3552 | 2.9% | 3539 | 3.99 | 11.12 | 10.95–11.19 | 21.68 | 0 |
| cycle-16-writers | source | 3539 | 3447–3552 | 2.9% | 319759 | 1.97 | 8.38 | 8.38–8.52 | 18.21 | 0 |

## Load generator CPU

Cores the load generator used, of the 4 it runs on. Where this comes close to all of them, the load generator set the pace and the figure is a lower bound on what the target can do.

| Scenario | cores, median | highest run |
| --- | ---: | ---: |
| source-10-events | 1.33 | 1.34 |
| source-50-events | 1.10 | 1.10 |
| source-200-events | 0.93 | 0.94 |
| conditional-append | 1.61 | 1.61 |
| cycle-at-1500-per-second | 0.38 | 0.38 |
| cycle-16-writers | 1.04 | 1.04 |

## Target CPU

Cores each container of the target used, median over the runs. Where this comes close to what the container is limited to, its CPU set the pace.

| Scenario | database | target |
| --- | ---: | ---: |
| source-10-events | 1.51 | 1.97 |
| source-50-events | 1.30 | 1.98 |
| source-200-events | 1.13 | 1.99 |
| conditional-append | 1.23 | 1.71 |
| cycle-at-1500-per-second | 0.88 | 0.73 |
| cycle-16-writers | 1.89 | 1.61 |
