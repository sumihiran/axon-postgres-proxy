# Performance summary: axon-postgres-proxy, 3 runs

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.7 in a separate container, default settings |
| Target version | 0.1.0-alpha.2 |
| Profile | baseline (30 s warm-up, 60 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0-alpha.2, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) CPU @ 2.60GHz, 16 logical CPUs, 64293 MiB, linux/x86_64 7.0.0-1021-gcp |
| Database container | postgres:18.7 (d476eb14946f), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit a767370 with uncommitted changes |
| Shared budget | perf-target-1 perf-database-1 in perf_target.slice: CPUs 1-2,9-10, memory 4096 MiB |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Runs:

- `axon-postgres-proxy-baseline-20261221-121717.json`, started 2026-12-21T12:17:17.92375319Z
- `axon-postgres-proxy-baseline-20261221-124652.json`, started 2026-12-21T12:46:52.714693398Z
- `axon-postgres-proxy-baseline-20261221-131627.json`, started 2026-12-21T13:16:27.420650299Z

Every figure is the median over the runs; ranges are the lowest and the highest run. Spread is that range of ops/s as a percentage of the median: a difference between two targets that is smaller than their spreads is not a finding. Latencies are in milliseconds; max is the worst of all runs.

| Scenario | Operation | ops/s | ops/s range | spread | units/s | p50 | p99 | p99 range | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 2275 | 2269–2303 | 1.5% | 2275 | 0.43 | 0.54 | 0.54–0.55 | 3.17 | 0 |
| append-single-16-writers | append | 16391 | 16315–16440 | 0.8% | 16391 | 0.90 | 1.55 | 1.54–1.56 | 134.78 | 0 |
| append-single-64-writers | append | 35609 | 34996–35751 | 2.1% | 35609 | 1.71 | 3.12 | 3.11–3.16 | 624.64 | 0 |
| append-batch-100 | append | 1058 | 1040–1062 | 2.1% | 105763 | 11.73 | 53.28 | 52.61–54.66 | 2064.38 | 0 |
| append-aggregate-16-writers | append | 13155 | 13147–13443 | 2.2% | 13155 | 1.17 | 1.94 | 1.90–1.95 | 326.14 | 0 |
| append-large-payload | append | 6874 | 6765–7009 | 3.5% | 6874 | 2.27 | 3.51 | 3.45–3.63 | 6.75 | 0 |
| append-at-1000-per-second | append | 1000 | 1000–1000 | 0.0% | 1000 | 0.51 | 0.66 | 0.65–0.67 | 3.09 | 0 |
| event-sourcing-short-history | append | 2171 | 2135–2178 | 2.0% | 2171 | 2.90 | 6.18 | 6.17–6.39 | 13.50 | 0 |
| event-sourcing-short-history | cycle | 2171 | 2135–2178 | 2.0% | 2171 | 7.09 | 14.19 | 14.11–14.38 | 26.43 | 0 |
| event-sourcing-short-history | load | 2171 | 2135–2178 | 2.0% | 216018 | 4.10 | 10.35 | 10.20–10.41 | 19.45 | 0 |
| event-sourcing-long-history | append | 649 | 638–653 | 2.3% | 649 | 3.85 | 11.65 | 11.61–11.86 | 19.30 | 0 |
| event-sourcing-long-history | cycle | 649 | 638–653 | 2.3% | 649 | 24.05 | 42.69 | 42.66–43.90 | 70.66 | 0 |
| event-sourcing-long-history | load | 649 | 638–653 | 2.3% | 294752 | 19.74 | 37.34 | 37.05–38.11 | 61.41 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 1–1 | 2.4% | 273333 | 729.60 | 754.17 | 732.67–763.90 | 763.90 | 0 |
| catch-up-1-subscriber | read-1000 | 273 | 270–277 | 2.3% | 273083 | 3.66 | 4.65 | 4.58–4.66 | 7.20 | 0 |
| catch-up-4-subscribers | full-pass | 3 | 3–3 | 1.6% | 620000 | 1290.24 | 1335.30 | 1324.03–1347.58 | 1350.65 | 0 |
| catch-up-4-subscribers | read-1000 | 620 | 610–624 | 2.3% | 619550 | 6.33 | 10.02 | 9.95–10.22 | 18.24 | 0 |
| live-stream-500-per-second | append | 500 | 500–500 | 0.0% | 500 | 0.55 | 0.71 | 0.71–0.76 | 1.86 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000–2000 | 0.0% | 2000 | 0.47 | 0.62 | 0.62–0.67 | 1.93 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000–2000 | 0.0% | 2000 | 0.53 | 0.69 | 0.69–0.70 | 6.29 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000–8000 | 0.0% | 8000 | 0.45 | 0.61 | 0.61–0.61 | 6.33 | 0 |
| tagged-append-16-writers | append | 4622 | 4597–4624 | 0.6% | 4622 | 1.77 | 3.41 | 3.40–3.48 | 10.78 | 0 |
| tagged-append-16-writers | cycle | 4622 | 4597–4624 | 0.6% | 4622 | 3.35 | 6.24 | 6.19–6.30 | 13.75 | 0 |
| tagged-append-16-writers | source | 4622 | 4597–4624 | 0.6% | 299525 | 1.51 | 3.75 | 3.71–3.81 | 10.94 | 0 |

## Load generator CPU

Cores the load generator used, of the 4 it runs on. Where this comes close to all of them, the load generator set the pace and the figure is a lower bound on what the target can do.

| Scenario | cores, median | highest run |
| --- | ---: | ---: |
| append-single-1-writer | 0.22 | 0.23 |
| append-single-16-writers | 1.31 | 1.31 |
| append-single-64-writers | 2.30 | 2.30 |
| append-batch-100 | 0.28 | 0.29 |
| append-aggregate-16-writers | 1.05 | 1.06 |
| append-large-payload | 0.64 | 0.64 |
| append-at-1000-per-second | 0.13 | 0.14 |
| event-sourcing-short-history | 0.71 | 0.72 |
| event-sourcing-long-history | 0.43 | 0.43 |
| catch-up-1-subscriber | 0.30 | 0.31 |
| catch-up-4-subscribers | 0.63 | 0.64 |
| live-stream-500-per-second | 0.11 | 0.12 |
| live-stream-2000-per-second | 0.39 | 0.39 |
| tagged-append-16-writers | 1.20 | 1.20 |

## Target CPU

Cores each container of the target used, median over the runs. Where this comes close to what the container is limited to, its CPU set the pace.

| Scenario | database | shared | target |
| --- | ---: | ---: | ---: |
| append-single-1-writer | 0.78 | 1.51 | 0.72 |
| append-single-16-writers | 1.14 | 2.92 | 1.78 |
| append-single-64-writers | 1.03 | 3.40 | 2.37 |
| append-batch-100 | 0.94 | 1.37 | 0.44 |
| append-aggregate-16-writers | 1.15 | 2.67 | 1.51 |
| append-large-payload | 1.07 | 2.02 | 0.95 |
| append-at-1000-per-second | 0.38 | 0.67 | 0.30 |
| event-sourcing-short-history | 2.43 | 3.84 | 1.41 |
| event-sourcing-long-history | 2.52 | 3.91 | 1.39 |
| catch-up-1-subscriber | 0.62 | 1.98 | 1.36 |
| catch-up-4-subscribers | 1.23 | 3.71 | 2.48 |
| live-stream-500-per-second | 0.23 | 0.46 | 0.23 |
| live-stream-2000-per-second | 0.70 | 1.61 | 0.91 |
| tagged-append-16-writers | 1.76 | 3.83 | 2.06 |
