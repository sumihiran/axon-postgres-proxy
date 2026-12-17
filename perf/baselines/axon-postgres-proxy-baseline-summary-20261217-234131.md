# Performance summary: axon-postgres-proxy, 3 runs

| | |
| --- | --- |
| Target | axon-postgres-proxy:server, single node, PostgreSQL 18.6 in a separate container, default settings |
| Target version | 0.1.0 |
| Profile | baseline (30 s warm-up, 60 s measured per scenario) |
| Load generator | axon-postgres-proxy-loadtest 0.1.0, 4 worker threads on CPUs 3-4,11-12 |
| Machine | Intel(R) Xeon(R) Platinum 8375C CPU @ 2.90GHz, 16 logical CPUs, 31549 MiB, linux/x86_64 7.0.0-1021-aws |
| Database container | postgres:18.6 (8bca9649e52d), pinned to CPUs 2,10, limited to 2 CPUs and 2048 MiB |
| Docker | engine 29.1.3, storage overlay2 on /mnt/perf/docker |
| Harness | commit f340d77 with uncommitted changes |
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (1827d7a82a42), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Runs:

- `axon-postgres-proxy-baseline-20261217-221522.json`, started 2026-12-17T22:15:22.1491889Z
- `axon-postgres-proxy-baseline-20261217-224454.json`, started 2026-12-17T22:44:54.465780823Z
- `axon-postgres-proxy-baseline-20261217-231436.json`, started 2026-12-17T23:14:36.764607329Z

Every figure is the median over the runs; ranges are the lowest and the highest run. Spread is that range of ops/s as a percentage of the median: a difference between two targets that is smaller than their spreads is not a finding. Latencies are in milliseconds; max is the worst of all runs.

| Scenario | Operation | ops/s | ops/s range | spread | units/s | p50 | p99 | p99 range | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| append-single-1-writer | append | 715 | 713–716 | 0.4% | 715 | 1.39 | 1.53 | 1.53–1.53 | 4.82 | 0 |
| append-single-16-writers | append | 8906 | 8830–8938 | 1.2% | 8906 | 2.00 | 2.99 | 2.98–3.01 | 7.57 | 0 |
| append-single-64-writers | append | 27782 | 27654–27809 | 0.6% | 27782 | 2.29 | 3.44 | 3.42–3.45 | 13.61 | 0 |
| append-batch-100 | append | 1019 | 988–1061 | 7.1% | 101947 | 10.62 | 21.98 | 20.48–22.89 | 2390.01 | 0 |
| append-aggregate-16-writers | append | 7886 | 7759–7987 | 2.9% | 7886 | 2.21 | 3.22 | 3.21–3.23 | 11.60 | 0 |
| append-large-payload | append | 6187 | 6168–6191 | 0.4% | 6187 | 2.43 | 4.31 | 4.28–4.31 | 8.62 | 0 |
| append-at-1000-per-second | append | 1000 | 1000–1000 | 0.0% | 1000 | 1.86 | 2.58 | 1.89–2.59 | 8.89 | 0 |
| event-sourcing-short-history | append | 2054 | 2045–2071 | 1.3% | 2054 | 1.84 | 5.31 | 5.29–5.39 | 15.39 | 0 |
| event-sourcing-short-history | cycle | 2054 | 2045–2071 | 1.3% | 2054 | 7.46 | 15.11 | 14.90–15.26 | 35.81 | 0 |
| event-sourcing-short-history | load | 2054 | 2045–2071 | 1.3% | 198474 | 4.72 | 11.47 | 11.27–11.57 | 27.21 | 0 |
| event-sourcing-long-history | append | 613 | 613–616 | 0.6% | 613 | 2.16 | 8.26 | 8.05–8.55 | 19.79 | 0 |
| event-sourcing-long-history | cycle | 613 | 613–616 | 0.6% | 613 | 25.42 | 44.29 | 43.97–44.67 | 67.20 | 0 |
| event-sourcing-long-history | load | 613 | 612–616 | 0.6% | 266846 | 22.06 | 40.29 | 39.94–40.61 | 65.66 | 0 |
| catch-up-1-subscriber | full-pass | 1 | 1–1 | 7.7% | 216667 | 918.53 | 942.59 | 922.62–994.82 | 994.82 | 0 |
| catch-up-1-subscriber | read-1000 | 218 | 205–222 | 8.1% | 217550 | 4.57 | 5.99 | 5.75–6.35 | 11.97 | 0 |
| catch-up-4-subscribers | full-pass | 2 | 2–2 | 0.8% | 430000 | 1832.96 | 1890.30 | 1882.11–1911.81 | 1915.90 | 0 |
| catch-up-4-subscribers | read-1000 | 435 | 431–436 | 1.3% | 435200 | 9.10 | 13.28 | 13.23–13.41 | 19.49 | 0 |
| live-stream-500-per-second | append | 500 | 500–500 | 0.0% | 500 | 1.52 | 2.02 | 1.56–2.15 | 6.08 | 0 |
| live-stream-500-per-second | deliver | 2000 | 2000–2000 | 0.0% | 2000 | 0.36 | 0.52 | 0.51–0.52 | 5.77 | 0 |
| live-stream-2000-per-second | append | 2000 | 2000–2000 | 0.0% | 2000 | 1.58 | 2.63 | 2.31–2.63 | 7.93 | 0 |
| live-stream-2000-per-second | deliver | 8000 | 8000–8000 | 0.0% | 8000 | 0.44 | 0.88 | 0.85–0.89 | 7.13 | 0 |
| tagged-append-16-writers | append | 3472 | 3470–3478 | 0.2% | 3472 | 1.43 | 3.79 | 3.79–3.86 | 14.15 | 0 |
| tagged-append-16-writers | cycle | 3472 | 3470–3478 | 0.2% | 3472 | 4.40 | 9.08 | 9.06–9.13 | 19.98 | 0 |
| tagged-append-16-writers | source | 3472 | 3470–3478 | 0.2% | 185263 | 2.19 | 6.11 | 6.10–6.12 | 16.99 | 0 |

## Load generator CPU

Cores the load generator used, of the 4 it runs on. Where this comes close to all of them, the load generator set the pace and the figure is a lower bound on what the target can do.

| Scenario | cores, median | highest run |
| --- | ---: | ---: |
| append-single-1-writer | 0.07 | 0.07 |
| append-single-16-writers | 0.57 | 0.57 |
| append-single-64-writers | 1.48 | 1.49 |
| append-batch-100 | 0.27 | 0.28 |
| append-aggregate-16-writers | 0.52 | 0.52 |
| append-large-payload | 0.49 | 0.49 |
| append-at-1000-per-second | 0.10 | 0.10 |
| event-sourcing-short-history | 0.58 | 0.58 |
| event-sourcing-long-history | 0.35 | 0.35 |
| catch-up-1-subscriber | 0.38 | 0.38 |
| catch-up-4-subscribers | 0.36 | 0.36 |
| live-stream-500-per-second | 0.08 | 0.08 |
| live-stream-2000-per-second | 0.27 | 0.28 |
| tagged-append-16-writers | 0.77 | 0.77 |
