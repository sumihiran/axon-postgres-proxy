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
| Stack settings | PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred PERF_AXON_POSTGRES_PROXY_IMAGE=axon-postgres-proxy:release PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 PERF_MONITOR_CPUSET=5,13 PERF_TARGET_CPUSET=1,9 |
| Target container | axon-postgres-proxy:release (c43b53bdae0d), pinned to CPUs 1,9, limited to 2 CPUs and 2048 MiB |

Runs:

- `axon-postgres-proxy-dcb-micro-20261220-230454.json`, started 2026-12-20T23:04:54.137873724Z
- `axon-postgres-proxy-dcb-micro-20261220-231641.json`, started 2026-12-20T23:16:41.708109493Z
- `axon-postgres-proxy-dcb-micro-20261220-232818.json`, started 2026-12-20T23:28:18.587317778Z

Every figure is the median over the runs; ranges are the lowest and the highest run. Spread is that range of ops/s as a percentage of the median: a difference between two targets that is smaller than their spreads is not a finding. Latencies are in milliseconds; max is the worst of all runs.

| Scenario | Operation | ops/s | ops/s range | spread | units/s | p50 | p99 | p99 range | max | errors |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| source-10-events | source | 12088 | 12086–12090 | 0.0% | 120876 | 1.29 | 2.29 | 2.28–2.30 | 8.67 | 0 |
| source-50-events | source | 4537 | 4526–4580 | 1.2% | 226857 | 3.38 | 6.17 | 6.13–6.22 | 19.55 | 0 |
| source-200-events | source | 1278 | 1271–1321 | 3.9% | 255673 | 12.15 | 19.89 | 18.54–19.98 | 33.34 | 0 |
| conditional-append | append | 18959 | 18939–18985 | 0.2% | 18959 | 0.80 | 1.38 | 1.37–1.39 | 22.99 | 0 |
| cycle-at-1500-per-second | append | 1500 | 1500–1500 | 0.0% | 1500 | 0.48 | 2.90 | 2.67–2.94 | 8.18 | 0 |
| cycle-at-1500-per-second | cycle | 1500 | 1500–1500 | 0.0% | 1500 | 1.50 | 5.52 | 5.24–5.75 | 13.46 | 0 |
| cycle-at-1500-per-second | source | 1500 | 1500–1500 | 0.0% | 94501 | 0.93 | 3.44 | 3.30–3.50 | 8.65 | 0 |
| cycle-16-writers | append | 2234 | 2205–2246 | 1.8% | 2234 | 1.74 | 5.26 | 5.26–5.29 | 11.65 | 0 |
| cycle-16-writers | cycle | 2234 | 2205–2246 | 1.8% | 2234 | 7.00 | 13.18 | 13.11–13.34 | 26.73 | 0 |
| cycle-16-writers | source | 2233 | 2205–2246 | 1.8% | 161507 | 5.08 | 10.29 | 10.29–10.54 | 21.61 | 0 |

## Load generator CPU

Cores the load generator used, of the 4 it runs on. Where this comes close to all of them, the load generator set the pace and the figure is a lower bound on what the target can do.

| Scenario | cores, median | highest run |
| --- | ---: | ---: |
| source-10-events | 1.16 | 1.16 |
| source-50-events | 0.57 | 0.58 |
| source-200-events | 0.33 | 0.34 |
| conditional-append | 1.56 | 1.57 |
| cycle-at-1500-per-second | 0.41 | 0.41 |
| cycle-16-writers | 0.59 | 0.60 |

## Target CPU

Cores each container of the target used, median over the runs. Where this comes close to what the container is limited to, its CPU set the pace.

| Scenario | database | target |
| --- | ---: | ---: |
| source-10-events | 1.86 | 1.94 |
| source-50-events | 1.99 | 1.32 |
| source-200-events | 1.99 | 0.91 |
| conditional-append | 1.17 | 1.79 |
| cycle-at-1500-per-second | 1.43 | 0.84 |
| cycle-16-writers | 1.99 | 1.14 |
