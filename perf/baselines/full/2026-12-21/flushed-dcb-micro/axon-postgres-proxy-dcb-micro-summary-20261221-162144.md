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
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=flushed PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Runs:

- `axon-postgres-proxy-dcb-micro-20261221-154955.json`, started 2026-12-21T15:49:55.636161294Z
- `axon-postgres-proxy-dcb-micro-20261221-160121.json`, started 2026-12-21T16:01:21.542409191Z
- `axon-postgres-proxy-dcb-micro-20261221-161236.json`, started 2026-12-21T16:12:36.88918764Z

Every figure is the median over the runs; ranges are the lowest and the highest run. Spread is that range of ops/s as a percentage of the median: a difference between two targets that is smaller than their spreads is not a finding. Latencies are in milliseconds; max is the worst of all runs.

| Scenario | Operation | ops/s | ops/s range | spread | units/s | p50 | p99 | p99 range | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 13654 | 13234–13754 | 3.8% | 136539 | 1.14 | 2.43 | 2.31–2.45 | 9.21 | 0 |
| source-50-events | source | 9422 | 9416–9437 | 0.2% | 471093 | 1.65 | 3.56 | 3.55–3.57 | 12.54 | 0 |
| source-200-events | source | 4268 | 4258–4295 | 0.9% | 853620 | 3.66 | 7.93 | 7.84–7.96 | 15.34 | 0 |
| conditional-append | append | 10151 | 10071–10153 | 0.8% | 10151 | 1.36 | 3.13 | 3.11–3.15 | 144.13 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500–1500 | 0.0% | 1500 | 0.69 | 2.05 | 1.96–2.06 | 34.66 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500–1500 | 0.0% | 1500 | 1.43 | 3.08 | 3.04–3.10 | 35.39 | 0 |
| cycle-at-1500-per-second | source | 1500 | 1500–1500 | 0.0% | 94501 | 0.63 | 0.97 | 0.92–1.02 | 4.33 | 0 |
| cycle-16-writers | append | 3714 | 3707–3736 | 0.8% | 3714 | 2.52 | 4.66 | 4.65–4.75 | 38.46 | 0 |
| cycle-16-writers | cycle | 3714 | 3707–3736 | 0.8% | 3714 | 4.08 | 7.92 | 7.85–7.93 | 41.92 | 0 |
| cycle-16-writers | source | 3714 | 3707–3736 | 0.8% | 326392 | 1.51 | 4.24 | 4.24–4.31 | 10.23 | 0 |

## Load generator CPU

Cores the load generator used, of the 4 it runs on. Where this comes close to all of them, the load generator set the pace and the figure is a lower bound on what the target can do.

| Scenario | cores, median | highest run |
| --- | ---: | ---: |
| source-10-events | 1.34 | 1.36 |
| source-50-events | 1.30 | 1.30 |
| source-200-events | 1.22 | 1.23 |
| conditional-append | 0.83 | 0.83 |
| cycle-at-1500-per-second | 0.41 | 0.43 |
| cycle-16-writers | 1.06 | 1.07 |

## Target CPU

Cores each container of the target used, median over the runs. Where this comes close to what the container is limited to, its CPU set the pace.

| Scenario | database | shared | target |
| --- | ---: | ---: | ---: |
| source-10-events | 1.73 | 3.98 | 2.24 |
| source-50-events | 1.68 | 3.99 | 2.31 |
| source-200-events | 1.54 | 3.99 | 2.45 |
| conditional-append | 0.81 | 1.98 | 1.16 |
| cycle-at-1500-per-second | 0.99 | 1.99 | 1.00 |
| cycle-16-writers | 1.76 | 3.64 | 1.88 |
