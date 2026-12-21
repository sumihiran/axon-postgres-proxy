# Performance report: tagged reads with memory for event bodies, on AWS

| | |
| --- | --- |
| Date | 20 December 2026, 23:04 UTC, to 21 December, 01:22 UTC |
| Target | Axon Postgres Proxy on PostgreSQL 18.7, single node: `0.1.0-alpha.1` (commit `f272f31`) and the branch `perf/dcb-micro` |
| Profile | `dcb-micro`, 6 scenarios, 3 runs of each of 4 variants |
| Machine | AWS EC2 `c6id.4xlarge`, 2 CPUs and 2 GB for the proxy, the same for PostgreSQL |
| Result | 0 errors in 12 runs; runs of one variant agree within 3.9% |

## Summary

- **Longer reads about double or triple.** With the branch at its defaults, tagged reads of 50
  events went from 4,537 to 8,760 a second (+93%) and reads of 200 events from 1,278 to 3,617
  (+183%).
- **Cycles gain 58%.** Reading 50 events and appending on a condition went from 2,234 to 3,539
  a second with 16 writers. At 1,500 cycles a second, p99 fell from 5.52 to 2.52 ms.
- **Short reads gain 16%**, from 12,088 to 14,028 a second. The proxy already used its 2 CPUs
  there.
- **The memory does it, and costs nothing when it holds nothing.** With the memory off or at
  1 MiB, longer reads and cycles are within 4% of the release. This settles what the
  [laptop's report](2026-12-20-tagged-reads.md) left open: a build with the memory off does not
  read long histories slower.
- **mimalloc alone gives 7%** on reads of 10 events and on conditional appends, where the proxy's
  CPU sets the pace.
- **The limit moved from PostgreSQL to the proxy.** PostgreSQL used all of its 2 CPUs on longer
  reads before, and 1.1 to 1.3 after. The proxy now uses all of its own.

## Objective

Measure on a quiet machine what the laptop could only show the direction of: what mimalloc and the
memory for event bodies give, and what the memory costs when it can't hold what is read.

## System under test

| Variant | Image | Memory for bodies |
| --- | --- | --- |
| `release` | `axon-postgres-proxy:release` (`c43b53bdae0d`), built from `v0.1.0-alpha.1` | Not there |
| `memory-none` | `axon-postgres-proxy:server` (`9d08e937df00`), built from the branch | `AXON_POSTGRES_PROXY_EVENT_CACHE_MB=0` |
| `memory-1` | The same | 1 MiB: 64 KB per shard, less than one history of 200 events |
| `memory-default` | The same | 256 MiB, the default |

The branch adds mimalloc as the allocator, the memory for bodies, and the metrics of tagged reads.
Every variant ran under the branch's harness and load generator, so the run reports say "commit
f272f31 with uncommitted changes"; the branch was not committed when it was measured.

| | |
| --- | --- |
| Durability | `AXON_POSTGRES_PROXY_APPEND_DURABILITY=deferred` |
| Database | `postgres:18.7` (`d476eb14946f`) in a container of its own, `shared_buffers` 512 MB, otherwise as `perf/compose.axon-postgres-proxy.yaml` sets it |
| Connections | 12 to the database, the default |
| Context | One DCB context, on a target started anew with empty storage for every scenario |

## Environment

| | |
| --- | --- |
| Machine | AWS EC2 `c6id.4xlarge`, `eu-west-2`, on demand |
| CPU | Intel Xeon Platinum 8375C @ 2.90 GHz, 16 CPUs |
| Memory | 31.5 GB |
| Storage | Docker's data on the local NVMe instance store |
| System | Linux 7.0.0-1021-aws, Docker 29.1.3 (overlay2) |
| Load generator | `axon-postgres-proxy-loadtest` 0.1.0-alpha.1, 4 worker threads, on the same machine |

| CPUs | What runs there |
| --- | --- |
| 1, 9 | The proxy: 2 CPUs, 2 GB |
| 2, 10 | PostgreSQL: 2 CPUs, 2 GB |
| 3, 11, 4, 12 | The load generator |
| 5, 13 | Prometheus, Grafana, PostgreSQL's exporter |

## Workload

`dcb-micro` gives every entity its history before it measures, so every variant reads the same
number of events. 16 writers, 512-byte payloads, one tag per entity, 30 s of warm-up and 30 s
measured.

| Scenario | What it does |
| --- | --- |
| `source-10-events`, `-50-`, `-200-` | Reads an entity's history, over 5,000 entities (1,000 at 200 events). Nothing is appended |
| `conditional-append` | Appends one event on the condition that the entity has none since the writer's last |
| `cycle-16-writers` | Reads, then appends on that condition, from 50 events per entity |
| `cycle-at-1500-per-second` | The same at a fixed rate, for latency |

## Method

`perf/run.sh` ran each variant's 3 runs, waiting for a quiet machine before each. The variants ran
one after the other, in the order of the table above. A figure is the median of a variant's 3
runs. The spread is the distance between the lowest and the highest run, as a share of the median;
a difference smaller than the spreads of the two variants is not a finding.

## Results

### Throughput

Operations a second, median of 3 runs, and the change from the release.

| Scenario | `release` | `memory-none` | `memory-1` | `memory-default` |
| --- | ---: | ---: | ---: | ---: |
| Reads, 10 events | 12,088 | 12,891 (+7%) | 12,372 (+2%) | 14,028 (+16%) |
| Reads, 50 events | 4,537 | 4,499 (−1%) | 4,539 (0%) | 8,760 (+93%) |
| Reads, 200 events | 1,278 | 1,282 (0%) | 1,328 (+4%) | 3,617 (+183%) |
| Conditional appends | 18,959 | 20,374 (+7%) | 20,368 (+7%) | 20,333 (+7%) |
| Cycles, 16 writers | 2,234 | 2,166 (−3%) | 2,268 (+2%) | 3,539 (+58%) |

The largest spread of any cell is 3.9% (`release`, reads of 200 events); most are under 2%. At
the default, reads of 200 events deliver 723,000 events a second.

`memory-none` and `memory-1` are the same build with almost the same behavior, and they differ by
up to 4% in both directions. Differences of that size between variants are the machine's, not the
code's. That covers the 3% fewer cycles with the memory off.

### Latency

Milliseconds, median of 3 runs.

| Scenario | | `release` | `memory-none` | `memory-1` | `memory-default` |
| --- | --- | ---: | ---: | ---: | ---: |
| Reads, 10 events | p50 | 1.29 | 1.20 | 1.25 | 1.13 |
| | p99 | 2.29 | 2.29 | 2.35 | 1.74 |
| Reads, 50 events | p50 | 3.38 | 3.42 | 3.38 | 1.82 |
| | p99 | 6.17 | 6.16 | 6.17 | 2.64 |
| Reads, 200 events | p50 | 12.15 | 12.12 | 11.68 | 4.42 |
| | p99 | 19.89 | 19.42 | 18.59 | 6.36 |
| Conditional appends | p50 | 0.80 | 0.74 | 0.74 | 0.74 |
| | p99 | 1.38 | 1.37 | 1.38 | 1.38 |
| Cycle at 1,500 a second | p50 | 1.50 | 1.45 | 1.43 | 1.01 |
| | p99 | 5.52 | 5.48 | 5.41 | 2.52 |

At the fixed rate, latency is measured from when a cycle was due, so it includes waiting behind
earlier ones.

### Where the CPU went

Cores used of the 2 each container has, median of 3 runs.

| Scenario | PostgreSQL, `release` | Proxy, `release` | PostgreSQL, `memory-default` | Proxy, `memory-default` |
| --- | ---: | ---: | ---: | ---: |
| Reads, 10 events | 1.86 | 1.94 | 1.51 | 1.97 |
| Reads, 50 events | 1.99 | 1.32 | 1.30 | 1.98 |
| Reads, 200 events | 1.99 | 0.91 | 1.13 | 1.99 |
| Conditional appends | 1.17 | 1.79 | 1.23 | 1.71 |
| Cycle at 1,500 a second | 1.43 | 0.84 | 0.88 | 0.73 |
| Cycles, 16 writers | 1.99 | 1.14 | 1.89 | 1.61 |

Before, PostgreSQL was the limit on every read longer than 10 events: it read and sent every
body. With the memory it only says which events match, and the proxy's 2 CPUs are the limit on
all three reads. More CPU for the proxy should now buy more reads, which it did not before.

At the same 1,500 cycles a second, the two containers together use 1.61 cores where they used
2.27.

The load generator used at most 1.62 of its 4 CPUs, so it did not set the pace anywhere.

## What could skew this

- **Few entities, read over and over.** Each of 5,000 entities is read hundreds of times, which
  is the best case for memory of what was read. `memory-1` is the other end: almost nothing held,
  and no loss. An application whose reads seldom repeat lands between the two.
- **Everything fits.** The read scenarios need about 30, 150 and 120 MB of the 256. The closed
  cycle appends until the histories outgrow it, so its figure includes histories forgotten and
  read again. How often was not recorded: `perf/run.sh` does not keep the memory's counters
  (`perf/micro.sh` does).
- **Variants in sequence.** Each variant's runs took 35 minutes, one variant after the other, so
  a drift of the machine over two hours would show as a difference between variants. The two
  variants that should match differ by up to 4%.
- **Three runs** of 30 seconds, on stores of at most 500,000 events.
- **One node.** With several, each has its own memory and reads what the others appended from
  PostgreSQL once.
- **Everything on one machine**, with no network between client, proxy and database. A database
  a network away makes each body not sent worth more.

## How to repeat

On a machine set up for `perf/run.sh` (see `perf/README.md`), with the release built as a second
image from a checkout of its own:

```bash
git worktree add --detach ../release v0.1.0-alpha.1
docker build -f ../release/docker/Dockerfile --target server -t axon-postgres-proxy:release ../release
docker builder prune --force --filter type=exec.cachemount   # or the next build links the release's crates
docker build -f docker/Dockerfile --target server -t axon-postgres-proxy:server .
export PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred
PERF_OUT=perf/baselines/dcb-micro/release PERF_AXON_POSTGRES_PROXY_IMAGE=axon-postgres-proxy:release perf/run.sh axon-postgres-proxy dcb-micro 3
PERF_OUT=perf/baselines/dcb-micro/memory-none PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=0 perf/run.sh axon-postgres-proxy dcb-micro 3
PERF_OUT=perf/baselines/dcb-micro/memory-1 PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=1 perf/run.sh axon-postgres-proxy dcb-micro 3
PERF_OUT=perf/baselines/dcb-micro/memory-default perf/run.sh axon-postgres-proxy dcb-micro 3
python3 -I perf/compare.py perf/baselines/dcb-micro/release/*summary*.md perf/baselines/dcb-micro/memory-default/*summary*.md perf/profiles/dcb-micro.toml
```

## Raw data

`perf/baselines/dcb-micro/2026-12-21/<variant>/`: every run's report (`.json` and `.md`) and the
summary of the variant's 3 runs.
