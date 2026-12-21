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
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Runs:

- `axon-postgres-proxy-dcb-micro-20261221-134610.json`, started 2026-12-21T13:46:10.817701079Z
- `axon-postgres-proxy-dcb-micro-20261221-135744.json`, started 2026-12-21T13:57:44.649692035Z
- `axon-postgres-proxy-dcb-micro-20261221-140918.json`, started 2026-12-21T14:09:18.89757265Z

Every figure is the median over the runs; ranges are the lowest and the highest run. Spread is that range of ops/s as a percentage of the median: a difference between two targets that is smaller than their spreads is not a finding. Latencies are in milliseconds; max is the worst of all runs.

| Scenario | Operation | ops/s | ops/s range | spread | units/s | p50 | p99 | p99 range | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 13592 | 13582–13787 | 1.5% | 135922 | 1.14 | 2.46 | 2.43–2.48 | 9.57 | 0 |
| source-50-events | source | 9440 | 9435–9443 | 0.1% | 471995 | 1.65 | 3.55 | 3.54–3.56 | 10.92 | 0 |
| source-200-events | source | 4297 | 4269–4299 | 0.7% | 859307 | 3.63 | 7.89 | 7.85–7.94 | 17.36 | 0 |
| conditional-append | append | 15062 | 14976–15155 | 1.2% | 15062 | 1.03 | 1.66 | 1.65–1.67 | 5.71 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500–1500 | 0.0% | 1500 | 0.52 | 0.76 | 0.76–0.76 | 13.53 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500–1500 | 0.0% | 1500 | 1.24 | 1.60 | 1.59–1.64 | 17.33 | 0 |
| cycle-at-1500-per-second | source | 1500 | 1500–1500 | 0.0% | 94501 | 0.63 | 0.84 | 0.83–0.86 | 5.01 | 0 |
| cycle-16-writers | append | 3738 | 3698–3781 | 2.2% | 3738 | 2.03 | 4.19 | 4.18–4.20 | 8.58 | 0 |
| cycle-16-writers | cycle | 3738 | 3698–3781 | 2.2% | 3738 | 4.08 | 8.34 | 8.32–8.37 | 18.50 | 0 |
| cycle-16-writers | source | 3738 | 3698–3781 | 2.2% | 333019 | 1.95 | 5.47 | 5.47–5.47 | 11.62 | 0 |

## Load generator CPU

Cores the load generator used, of the 4 it runs on. Where this comes close to all of them, the load generator set the pace and the figure is a lower bound on what the target can do.

| Scenario | cores, median | highest run |
| --- | ---: | ---: |
| source-10-events | 1.34 | 1.35 |
| source-50-events | 1.29 | 1.30 |
| source-200-events | 1.22 | 1.22 |
| conditional-append | 1.21 | 1.22 |
| cycle-at-1500-per-second | 0.40 | 0.40 |
| cycle-16-writers | 1.11 | 1.12 |

## Target CPU

Cores each container of the target used, median over the runs. Where this comes close to what the container is limited to, its CPU set the pace.

| Scenario | database | shared | target |
| --- | ---: | ---: | ---: |
| source-10-events | 1.74 | 3.99 | 2.25 |
| source-50-events | 1.68 | 3.99 | 2.31 |
| source-200-events | 1.54 | 3.99 | 2.46 |
| conditional-append | 1.14 | 2.83 | 1.69 |
| cycle-at-1500-per-second | 0.94 | 1.93 | 0.99 |
| cycle-16-writers | 1.91 | 3.83 | 1.92 |
