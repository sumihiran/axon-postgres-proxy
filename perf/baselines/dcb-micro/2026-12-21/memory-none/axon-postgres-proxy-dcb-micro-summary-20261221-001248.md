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
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=0 PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:server (9d08e937df00), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Runs:

- `axon-postgres-proxy-dcb-micro-20261220-234013.json`, started 2026-12-20T23:40:13.688368232Z
- `axon-postgres-proxy-dcb-micro-20261220-235211.json`, started 2026-12-20T23:52:11.23556511Z
- `axon-postgres-proxy-dcb-micro-20261221-000348.json`, started 2026-12-21T00:03:48.87338239Z

Every figure is the median over the runs; ranges are the lowest and the highest run. Spread is that range of ops/s as a percentage of the median: a difference between two targets that is smaller than their spreads is not a finding. Latencies are in milliseconds; max is the worst of all runs.

| Scenario | Operation | ops/s | ops/s range | spread | units/s | p50 | p99 | p99 range | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12891 | 12771–12912 | 1.1% | 128908 | 1.20 | 2.29 | 2.28–2.30 | 10.83 | 0 |
| source-50-events | source | 4499 | 4474–4524 | 1.1% | 224943 | 3.42 | 6.16 | 6.15–6.21 | 15.94 | 0 |
| source-200-events | source | 1282 | 1263–1290 | 2.1% | 256440 | 12.12 | 19.42 | 19.31–19.79 | 33.28 | 0 |
| conditional-append | append | 20374 | 20345–20447 | 0.5% | 20374 | 0.74 | 1.37 | 1.36–1.39 | 20.70 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500–1500 | 0.0% | 1500 | 0.46 | 2.92 | 2.81–3.01 | 14.93 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500–1500 | 0.0% | 1500 | 1.45 | 5.48 | 5.47–5.88 | 18.73 | 0 |
| cycle-at-1500-per-second | source | 1500 | 1500–1500 | 0.0% | 94501 | 0.90 | 3.42 | 3.37–3.66 | 14.36 | 0 |
| cycle-16-writers | append | 2166 | 2118–2186 | 3.2% | 2166 | 1.69 | 5.33 | 5.10–5.48 | 14.73 | 0 |
| cycle-16-writers | cycle | 2166 | 2118–2186 | 3.2% | 2166 | 7.22 | 13.43 | 13.31–13.85 | 26.45 | 0 |
| cycle-16-writers | source | 2166 | 2118–2186 | 3.1% | 155970 | 5.36 | 10.58 | 10.49–10.84 | 23.23 | 0 |

## Load generator CPU

Cores the load generator used, of the 4 it runs on. Where this comes close to all of them, the load generator set the pace and the figure is a lower bound on what the target can do.

| Scenario | cores, median | highest run |
| --- | ---: | ---: |
| source-10-events | 1.23 | 1.23 |
| source-50-events | 0.56 | 0.57 |
| source-200-events | 0.33 | 0.33 |
| conditional-append | 1.62 | 1.62 |
| cycle-at-1500-per-second | 0.41 | 0.42 |
| cycle-16-writers | 0.58 | 0.59 |

## Target CPU

Cores each container of the target used, median over the runs. Where this comes close to what the container is limited to, its CPU set the pace.

| Scenario | database | target |
| --- | ---: | ---: |
| source-10-events | 1.95 | 1.92 |
| source-50-events | 1.99 | 1.14 |
| source-200-events | 1.99 | 0.81 |
| conditional-append | 1.22 | 1.72 |
| cycle-at-1500-per-second | 1.44 | 0.79 |
| cycle-16-writers | 1.99 | 1.02 |
