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
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=flushed PERF_AXON_POSTGRES_PROXY_IMAGE=ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 PERF_COMPOSE_EXTRA=perf/compose.shared.yaml PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 PERF_TARGET_SLICE=perf_target.slice |
| Target container | ghcr.io/sumihiran/axon-postgres-proxy:0.1.0-alpha.2@sha256:5949491aef09078b1498dbec8524bcf79d48989189fe38ab9d6ac8679832e534 (2b927ccb509c), pinned to CPUs 1,9,2,10, limited to 4 CPUs and 4096 MiB |

Runs:

- `axon-postgres-proxy-baseline-20261221-142101.json`, started 2026-12-21T14:21:01.015687414Z
- `axon-postgres-proxy-baseline-20261221-145036.json`, started 2026-12-21T14:50:36.080129163Z
- `axon-postgres-proxy-baseline-20261221-152011.json`, started 2026-12-21T15:20:11.946129959Z

Every figure is the median over the runs; ranges are the lowest and the highest run. Spread is that range of ops/s as a percentage of the median: a difference between two targets that is smaller than their spreads is not a finding. Latencies are in milliseconds; max is the worst of all runs.

| Scenario | Operation | ops/s | ops/s range | spread | units/s | p50 | p99 | p99 range | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 1743 | 1723–1767 | 2.6% | 1743 | 0.56 | 0.70 | 0.69–0.71 | 34.56 | 0 |
| append-single-16-writers | append | 11555 | 11542–11661 | 1.0% | 11555 | 1.15 | 3.04 | 3.02–3.05 | 518.40 | 0 |
| append-single-64-writers | append | 27443 | 26237–27565 | 4.8% | 27443 | 1.96 | 4.95 | 4.75–5.44 | 993.28 | 0 |
| append-batch-100 | append | 955 | 953–967 | 1.5% | 95457 | 12.06 | 47.33 | 47.20–52.77 | 1599.49 | 0 |
| append-aggregate-16-writers | append | 9239 | 9189–9396 | 2.2% | 9239 | 1.45 | 3.17 | 3.15–3.19 | 567.29 | 0 |
| append-large-payload | append | 5948 | 5918–5971 | 0.9% | 5948 | 2.55 | 4.14 | 4.11–4.15 | 41.22 | 0 |
| append-at-1000-per-second | append | 1000 | 1000–1000 | 0.0% | 1000 | 0.66 | 0.86 | 0.86–2.55 | 33.76 | 0 |
| event-sourcing-short-history | append | 2207 | 2201–2217 | 0.7% | 2207 | 3.77 | 7.08 | 7.05–7.09 | 41.79 | 0 |
| event-sourcing-short-history | cycle | 2207 | 2201–2217 | 0.7% | 2207 | 6.95 | 13.34 | 13.19–13.36 | 49.25 | 0 |
| event-sourcing-short-history | load | 2207 | 2201–2217 | 0.7% | 218389 | 3.07 | 7.91 | 7.88–8.00 | 18.22 | 0 |
| event-sourcing-long-history | append | 662 | 662–663 | 0.2% | 662 | 6.36 | 14.90 | 14.79–14.94 | 47.58 | 0 |
| event-sourcing-long-history | cycle | 662 | 662–663 | 0.2% | 662 | 23.52 | 43.20 | 42.91–43.30 | 79.81 | 0 |
| event-sourcing-long-history | load | 662 | 662–663 | 0.2% | 304516 | 16.85 | 34.27 | 34.24–34.30 | 56.16 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 1–1 | 0.0% | 280000 | 711.17 | 728.58 | 721.92–736.77 | 736.77 | 0 |
| catch-up-1-subscriber | read-1000 | 281 | 279–281 | 0.9% | 281133 | 3.56 | 4.50 | 4.47–4.50 | 9.34 | 0 |
| catch-up-4-subscribers | full-pass | 3 | 3–3 | 0.5% | 616667 | 1293.31 | 1327.10 | 1326.08–1344.51 | 1352.70 | 0 |
| catch-up-4-subscribers | read-1000 | 618 | 614–620 | 1.0% | 618050 | 6.36 | 10.06 | 10.03–10.10 | 20.80 | 0 |
| live-stream-500-per-second | append | 500 | 500–500 | 0.0% | 500 | 0.70 | 0.89 | 0.89–0.92 | 29.39 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000–2000 | 0.0% | 2000 | 0.61 | 0.81 | 0.80–0.82 | 29.30 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000–2000 | 0.0% | 2000 | 0.72 | 1.90 | 1.89–2.84 | 37.92 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000–8000 | 0.0% | 8000 | 0.64 | 1.71 | 1.66–2.60 | 38.30 | 0 |
| tagged-append-16-writers | append | 4524 | 4504–4557 | 1.2% | 4524 | 2.18 | 3.89 | 3.88–3.93 | 84.22 | 0 |
| tagged-append-16-writers | cycle | 4524 | 4504–4557 | 1.2% | 4524 | 3.40 | 5.93 | 5.92–5.98 | 84.86 | 0 |
| tagged-append-16-writers | source | 4524 | 4504–4557 | 1.2% | 279306 | 1.17 | 2.87 | 2.84–2.88 | 8.99 | 0 |

## Load generator CPU

Cores the load generator used, of the 4 it runs on. Where this comes close to all of them, the load generator set the pace and the figure is a lower bound on what the target can do.

| Scenario | cores, median | highest run |
| --- | ---: | ---: |
| append-single-1-writer | 0.18 | 0.18 |
| append-single-16-writers | 0.90 | 0.91 |
| append-single-64-writers | 1.76 | 1.78 |
| append-batch-100 | 0.24 | 0.24 |
| append-aggregate-16-writers | 0.75 | 0.76 |
| append-large-payload | 0.55 | 0.56 |
| append-at-1000-per-second | 0.13 | 0.14 |
| event-sourcing-short-history | 0.70 | 0.70 |
| event-sourcing-long-history | 0.44 | 0.44 |
| catch-up-1-subscriber | 0.31 | 0.31 |
| catch-up-4-subscribers | 0.63 | 0.63 |
| live-stream-500-per-second | 0.10 | 0.11 |
| live-stream-2000-per-second | 0.39 | 0.39 |
| tagged-append-16-writers | 1.12 | 1.12 |

## Target CPU

Cores each container of the target used, median over the runs. Where this comes close to what the container is limited to, its CPU set the pace.

| Scenario | database | shared | target |
| --- | ---: | ---: | ---: |
| append-single-1-writer | 0.67 | 1.23 | 0.56 |
| append-single-16-writers | 0.80 | 2.06 | 1.26 |
| append-single-64-writers | 0.79 | 2.65 | 1.86 |
| append-batch-100 | 0.78 | 1.16 | 0.38 |
| append-aggregate-16-writers | 0.82 | 1.86 | 1.05 |
| append-large-payload | 0.94 | 1.76 | 0.82 |
| append-at-1000-per-second | 0.42 | 0.71 | 0.30 |
| event-sourcing-short-history | 2.34 | 3.74 | 1.39 |
| event-sourcing-long-history | 2.52 | 3.89 | 1.38 |
| catch-up-1-subscriber | 0.62 | 2.00 | 1.38 |
| catch-up-4-subscribers | 1.24 | 3.71 | 2.48 |
| live-stream-500-per-second | 0.24 | 0.47 | 0.22 |
| live-stream-2000-per-second | 0.83 | 1.74 | 0.92 |
| tagged-append-16-writers | 1.60 | 3.56 | 1.96 |
