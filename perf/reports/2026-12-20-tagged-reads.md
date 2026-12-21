# Performance report: tagged reads, and what made them faster

| | |
| --- | --- |
| Date | 20 December 2026 |
| Target | Axon Postgres Proxy on PostgreSQL 18.7, single node: `0.1.0-alpha.1` (commit `f272f31`) and the branch `perf/dcb-micro` |
| Profiles | `dcb-micro` (30 s warm-up, 30 s measured) and `dcb-micro-quick` (10 s, 20 s) |
| Machine | A laptop: Apple M4 Pro, Docker Desktop. Noisy; see [what could skew this](#what-could-skew-this) |
| Result | 0 errors. With mimalloc and memory for event bodies, 44 to 101% more tagged reads and 60% more read-and-append cycles than before |

## Summary

- **The read was the slow half.** A tagged read of 50 events ran 8,700 to 9,500 times a second, a
  conditional append 22,000 to 27,000 times.
- **Two changes together about doubled it.** With mimalloc as the allocator and the bodies of
  events kept in the node's memory, reads of 50 events went from 8,746 to 17,575 a second and
  cycles from 4,728 to 7,586.
- **Neither did it alone.** mimalloc alone gave 13 to 26% on reads of 10 events. The memory for
  bodies moves work from PostgreSQL to the node, which then needs the CPU the allocator was
  wasting.
- **With the memory turned off, longer reads may be slower than before.** Reads of 50 events were
  23 and 27% lower with mimalloc alone in the two comparisons, and cycles 7 and 16% lower. The
  spreads are as large as the differences. A quiet machine has since measured it and found no
  such loss: see [the report from AWS](2026-12-21-tagged-reads-aws.md).
- **These are a laptop's figures.** Runs of one image differed by up to 50%. The direction held
  in every round. [The report from AWS](2026-12-21-tagged-reads-aws.md) has the sizes.

## Objective

Find out why a tagged read costs what it does, try the known remedies, and measure what was built
from them.

## System under test

| | |
| --- | --- |
| Before | `axon-postgres-proxy:server` built from `f272f31`, default settings |
| After | The same built from the branch: mimalloc, and `AXON_POSTGRES_PROXY_EVENT_CACHE_MB` at its default of 256, or at 0 |
| Durability | `AXON_POSTGRES_PROXY_APPEND_DURABILITY=deferred` |
| Database | `postgres:18.7` in a container of its own, `shared_buffers` 512 MB, otherwise as `perf/compose.axon-postgres-proxy.yaml` sets it |
| Limits | 2 CPUs and 2 GB for the proxy, the same for PostgreSQL, on CPUs of their own |
| Load generator | `axon-postgres-proxy-loadtest` in a container on the same Docker network, 4 threads on CPUs 4-7 |

Docker Desktop ran with 14 CPUs and 16 GB on a machine with 14 cores and 48 GB.

## Workload

The baseline's tagged scenario starts from an empty context, so histories grow with the cycles a
target manages and a faster target reads more per cycle. `dcb-micro` gives every entity its
history first. 16 writers, 512-byte payloads, one tag per entity.

| Scenario | What it does |
| --- | --- |
| `source-10-events`, `-50-`, `-200-` | Reads an entity's history, over 5,000 entities (1,000 at 200 events). Nothing is appended |
| `conditional-append` | Appends one event on the condition that the entity has none since the writer's last |
| `cycle-16-writers` | Reads, then appends on that condition, from 50 events per entity |
| `cycle-at-1500-per-second` | The same at a fixed rate, for latency |

## Method

`perf/micro.sh` starts the target with empty storage for every scenario, loads the histories, and
keeps each scenario's report with the proxy's metrics and the database's statistics. Labels that
are compared ran in turn, round by round, in alternating order. A figure is the median of a label's
runs; with two runs that is their mean. The spread is the distance between the lowest and highest
run, as a share of the median.

## Results

### What was built

`dcb-micro-quick`, 2 runs each, in turn. Operations per second, spread in brackets.

| Scenario | Before | After, memory for bodies off | After |
| --- | ---: | ---: | ---: |
| Read, 10 events | 19,574 (10%) | 22,203 (0%) | 28,261 (5%) |
| Read, 50 events | 8,746 (7%) | 6,387 (81%) | 17,575 (12%) |
| Conditional append | 26,953 (2%) | 26,579 (20%) | 30,839 (1%) |
| Read-and-append cycle | 4,728 (2%) | 3,975 (10%) | 7,586 (1%) |

| Read of 50 events | Before | After |
| --- | ---: | ---: |
| p50 | 1.75 ms | 0.88 ms |
| p99 | 3.32 ms | 1.52 ms |
| Proxy CPU, of 2 | 1.48 | 1.96 |
| PostgreSQL CPU, of 2 | 1.95 | 1.43 |

Before, PostgreSQL set the pace on reads of 50 events. After, the proxy does.

With the memory off, one run of the 50-event read gave 8,967 a second and the other 3,806. The low
run is unexplained. The cycle was lower than before with the memory off in both runs (3,782 and
4,169 against 4,679 and 4,777). The prototype's rounds showed the same direction for mimalloc alone
(below), so a build with the memory off may read long histories slower than the release did.
PostgreSQL sets the pace there, and a proxy that asks faster may only crowd it.

The proxy's own counters for the last run of each scenario:

| Scenario | Bodies from memory | Bodies from PostgreSQL | Read after a miss | Memory held |
| --- | ---: | ---: | ---: | ---: |
| Read, 10 events | 8,623,220 | 50,000 | 0 | 30 MB |
| Read, 50 events | 27,376,200 | 250,000 | 0 | 149 MB |
| Read-and-append cycle | 15,825,183 | 1,567,564 | 0 | 268 MB |

In the read scenarios PostgreSQL sent each body once. The cycle filled the 256 MiB, and the proxy
forgot histories and read them again, each time in the one statement a read takes anyway.

### The unchanged proxy

`dcb-micro`, 2 runs.

| Scenario | Median | Spread | p50 | p99 |
| --- | ---: | ---: | ---: | ---: |
| Reads/s, 10 events | 20,745 | 43% | 0.78 ms | 1.42 ms |
| Reads/s, 50 events | 9,487 | 23% | 1.58 ms | 4.07 ms |
| Reads/s, 200 events | 2,996 | 12% | 5.12 ms | 10.03 ms |
| Conditional appends/s | 22,254 | 33% | 0.60 ms | 2.69 ms |
| Cycles/s, 16 writers | 4,234 | 14% | 3.66 ms | 7.34 ms |
| Cycle at 1,500/s | 1,500 | 0% | 1.03 ms | 2.63 and 136 ms |

Run 1 was taken while other containers were building, which is most of the spread.

### Where a read's time goes

A profile of the proxy outside Docker (`sample` on macOS, time on CPU only):

| Share of the proxy's CPU | 10 events | 50 events |
| --- | ---: | ---: |
| Socket calls | 46% | 32% |
| Allocator | 11% | 14% |
| PostgreSQL client | Not broken out | 11% |
| HTTP/2 and gRPC | 10% | 8% |
| Locks | Not broken out | 8% |
| Copying | Not broken out | 6% |
| Encoding and decoding events | Not broken out | 5% |

The read statement alone, with `pgbench` on 4 connections against 50-event histories:

| Statement | Per second |
| --- | ---: |
| As it is: positions and every body | 16,200 to 16,500 |
| Bodies fetched with one array lookup | 17,200 to 17,600 |
| Positions only | 44,000 to 45,000 |

PostgreSQL already used one plan for all executions of the read (279 plans for 725,055 calls).

### What the prototype tried

`dcb-micro-quick`, 3 runs each, in turn. Medians, operations per second. The cache here was the
prototype's, which kept single bodies in 512 MB.

| Variant | Read, 10 events | Read, 50 events | Conditional append | Cycle |
| --- | ---: | ---: | ---: | ---: |
| Unchanged | 24,289 | 10,776 | 25,721 | 4,906 |
| Cache | 23,541 | 9,729 | 19,364 | 5,727 |
| mimalloc | 30,644 | 8,302 | 31,225 | 4,556 |
| mimalloc, whole-program optimisation | 29,776 | 9,638 | 25,183 | 4,785 |
| mimalloc, cache | 33,770 | 18,802 | 34,255 | 9,448 |
| mimalloc, whole-program optimisation, cache | 25,761 | 19,681 | 36,098 | 9,883 |

Spreads were 3 to 77%. Round 1 of the unchanged proxy and of the cache alone overlapped an image
build.

| Tried | Outcome |
| --- | --- |
| mimalloc | Built |
| Bodies in the node's memory | Built, as histories per criteria, not single bodies |
| Whole-program optimisation (`lto = "fat"`, one codegen unit) | Dropped: nothing over mimalloc alone |
| One plan for all executions of the read | Dropped: PostgreSQL does that already |
| Bodies fetched with one array lookup | Dropped: 5 to 7% on the statement alone |
| Events passed through without decoding | Not tried: decoding is 5% of the proxy's CPU |
| Reads that arrive together answered by one statement | Not tried. Socket calls are the largest share left |

## What the metrics showed, and what was missing

Before this work a tagged read had a request counter, a gauge of reads in progress, and the time
to the first reply among the RPC durations. Nothing said how long a read took, how many events it
returned, or where the time went. Added: `axon_postgres_proxy_events_source_duration_seconds`, the
events returned under `axon_postgres_proxy_events_delivered_total{kind="source"}`, and the counters
and the gauge of the memory for bodies shown above. Still missing: how long a read waits for a
database connection.

## What could skew this

- **A laptop, not a quiet server.** Another project's containers built and ran during some rounds,
  and the desktop was in use. Runs of one image differed by up to 50%, one by 81%. Compared labels
  ran in turn, so a slow spell hit all of them, but not evenly.
- **Docker Desktop.** The containers run in a virtual machine whose CPUs macOS schedules. Pinning
  a container to CPUs pins it inside that machine only.
- **Few entities, read over and over.** 5,000 entities read hundreds of times each is the best
  case for memory of what was read. An application whose reads seldom repeat gains less.
- **Two or three runs**, of 20 or 30 seconds, on stores of at most 500,000 events.
- **One node.** With several, each has its own memory and reads what the others appended from
  PostgreSQL once.
- **Everything on one machine**, with no network between client, proxy and database.

## How to repeat

```bash
docker build -f perf/loadtest/Dockerfile -t axon-postgres-proxy-loadtest .
docker build -f docker/Dockerfile --target server -t axon-postgres-proxy:server .
export PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred
PERF_LABEL=cache perf/micro.sh axon-postgres-proxy dcb-micro-quick 2
PERF_LABEL=no-cache PERF_AXON_POSTGRES_PROXY_EVENT_CACHE_MB=0 perf/micro.sh axon-postgres-proxy dcb-micro-quick 2
python3 -I perf/micro.py perf/baselines/micro/no-cache perf/baselines/micro/cache
```

For "before", build the image from `v0.1.0-alpha.1` under another tag and give it in
`PERF_AXON_POSTGRES_PROXY_IMAGE`.

## Raw data

`perf/baselines/micro/2026-12-20/<label>/run-<n>/`: each scenario's report, the proxy's metrics, and
the database's statistics.

| Label | What ran |
| --- | --- |
| `f-base`, `f-nocache`, `f-cache` | Before, after with the memory off, after: "What was built" |
| `proxy-base` | The unchanged proxy, full profile |
| `proxy-mimalloc-cache` | The prototype with mimalloc and its cache, full profile |
| `q-base`, `q-cache`, `q-mimalloc`, `q-fat`, `q-mimalloc-cache`, `q-fat-cache` | "What the prototype tried" |
