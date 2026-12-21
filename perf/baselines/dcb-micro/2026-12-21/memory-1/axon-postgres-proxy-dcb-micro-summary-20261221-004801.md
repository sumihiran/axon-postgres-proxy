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
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=1 PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Runs:

- `axon-postgres-proxy-dcb-micro-20261221-001525.json`, started 2026-12-21T00:15:25.822354973Z
- `axon-postgres-proxy-dcb-micro-20261221-002713.json`, started 2026-12-21T00:27:13.636433164Z
- `axon-postgres-proxy-dcb-micro-20261221-003901.json`, started 2026-12-21T00:39:01.231589829Z

Every figure is the median over the runs; ranges are the lowest and the highest run. Spread is that range of ops/s as a percentage of the median: a difference between two targets that is smaller than their spreads is not a finding. Latencies are in milliseconds; max is the worst of all runs.

| Scenario | Operation | ops/s | ops/s range | spread | units/s | p50 | p99 | p99 range | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12372 | 12305–12486 | 1.5% | 123723 | 1.25 | 2.35 | 2.35–2.41 | 8.83 | 0 |
| source-50-events | source | 4539 | 4516–4596 | 1.8% | 226957 | 3.38 | 6.17 | 6.09–6.24 | 17.50 | 0 |
| source-200-events | source | 1328 | 1305–1333 | 2.1% | 265633 | 11.68 | 18.59 | 18.57–19.12 | 32.08 | 0 |
| conditional-append | append | 20368 | 20153–20572 | 2.1% | 20368 | 0.74 | 1.38 | 1.34–1.39 | 15.37 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500–1500 | 0.0% | 1500 | 0.46 | 2.67 | 2.57–2.83 | 14.15 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500–1500 | 0.0% | 1500 | 1.43 | 5.41 | 5.28–5.54 | 15.36 | 0 |
| cycle-at-1500-per-second | source | 1500 | 1500–1500 | 0.0% | 94501 | 0.89 | 3.40 | 3.37–3.41 | 13.07 | 0 |
| cycle-16-writers | append | 2268 | 2226–2271 | 2.0% | 2268 | 1.69 | 5.22 | 5.17–5.22 | 22.59 | 0 |
| cycle-16-writers | cycle | 2268 | 2226–2271 | 2.0% | 2268 | 6.88 | 13.08 | 13.05–13.20 | 32.03 | 0 |
| cycle-16-writers | source | 2268 | 2226–2272 | 2.0% | 165831 | 5.01 | 10.26 | 10.19–10.41 | 30.75 | 0 |

## Load generator CPU

Cores the load generator used, of the 4 it runs on. Where this comes close to all of them, the load generator set the pace and the figure is a lower bound on what the target can do.

| Scenario | cores, median | highest run |
| --- | ---: | ---: |
| source-10-events | 1.18 | 1.18 |
| source-50-events | 0.58 | 0.58 |
| source-200-events | 0.35 | 0.35 |
| conditional-append | 1.61 | 1.62 |
| cycle-at-1500-per-second | 0.41 | 0.41 |
| cycle-16-writers | 0.60 | 0.60 |

## Target CPU

Cores each container of the target used, median over the runs. Where this comes close to what the container is limited to, its CPU set the pace.

| Scenario | database | target |
| --- | ---: | ---: |
| source-10-events | 1.94 | 1.93 |
| source-50-events | 1.99 | 1.23 |
| source-200-events | 1.99 | 0.87 |
| conditional-append | 1.22 | 1.72 |
| cycle-at-1500-per-second | 1.39 | 0.82 |
| cycle-16-writers | 1.99 | 1.09 |
