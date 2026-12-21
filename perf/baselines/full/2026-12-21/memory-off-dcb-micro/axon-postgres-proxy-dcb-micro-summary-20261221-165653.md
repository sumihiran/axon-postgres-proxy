# Performance summary: axon-postgres-proxy, 3 runs

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Profile | dcb-micro (30 s warm-up, 30 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=0 PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Runs:

- `axon-postgres-proxy-dcb-micro-20261221-162411.json`, started 2026-12-21T16:24:11.082815974Z
- `axon-postgres-proxy-dcb-micro-20261221-163605.json`, started 2026-12-21T16:36:05.027785292Z
- `axon-postgres-proxy-dcb-micro-20261221-164748.json`, started 2026-12-21T16:47:48.391519798Z

Every figure is the median over the runs; ranges are the lowest and the highest run. Spread is that range of ops/s as a percentage of the median: a difference between two targets that is smaller than their spreads is not a finding. Latencies are in milliseconds; max is the worst of all runs.

| Scenario | Operation | ops/s | ops/s range | spread | units/s | p50 | p99 | p99 range | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 11243 | 11219–11300 | 0.7% | 112426 | 1.36 | 2.61 | 2.58–2.62 | 8.74 | 0 |
| source-50-events | source | 5281 | 5279–5342 | 1.2% | 264027 | 2.91 | 5.38 | 5.31–5.38 | 10.75 | 0 |
| source-200-events | source | 1846 | 1842–1848 | 0.3% | 369220 | 8.31 | 15.40 | 15.26–15.52 | 28.99 | 0 |
| conditional-append | append | 15084 | 15008–15095 | 0.6% | 15084 | 1.03 | 1.66 | 1.66–1.67 | 4.82 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500–1500 | 0.0% | 1500 | 0.52 | 1.28 | 1.26–1.29 | 11.31 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500–1500 | 0.0% | 1500 | 1.59 | 2.88 | 2.86–2.92 | 13.91 | 0 |
| cycle-at-1500-per-second | source | 1500 | 1500–1500 | 0.0% | 94501 | 0.96 | 1.72 | 1.72–1.75 | 6.93 | 0 |
| cycle-16-writers | append | 2845 | 2836–2897 | 2.1% | 2845 | 2.35 | 4.66 | 4.65–4.71 | 11.02 | 0 |
| cycle-16-writers | cycle | 2845 | 2836–2897 | 2.1% | 2845 | 5.45 | 10.07 | 9.89–10.13 | 18.40 | 0 |
| cycle-16-writers | source | 2845 | 2836–2897 | 2.1% | 221815 | 3.01 | 7.07 | 6.82–7.14 | 15.30 | 0 |

## Load generator CPU

Cores the load generator used, of the 4 it runs on. Where this comes close to all of them, the load generator set the pace and the figure is a lower bound on what the target can do.

| Scenario | cores, median | highest run |
| --- | ---: | ---: |
| source-10-events | 1.15 | 1.16 |
| source-50-events | 0.74 | 0.75 |
| source-200-events | 0.49 | 0.49 |
| conditional-append | 1.21 | 1.21 |
| cycle-at-1500-per-second | 0.41 | 0.41 |
| cycle-16-writers | 0.79 | 0.80 |

## Target CPU

Cores each container of the target used, median over the runs. Where this comes close to what the container is limited to, its CPU set the pace.

| Scenario | database | shared | target |
| --- | ---: | ---: | ---: |
| source-10-events | 1.87 | 3.86 | 1.99 |
| source-50-events | 2.35 | 3.84 | 1.49 |
| source-200-events | 2.65 | 3.89 | 1.25 |
| conditional-append | 1.14 | 2.84 | 1.69 |
| cycle-at-1500-per-second | 1.44 | 2.49 | 1.05 |
| cycle-16-writers | 2.40 | 3.83 | 1.44 |
