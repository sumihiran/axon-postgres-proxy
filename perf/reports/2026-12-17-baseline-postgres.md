# Performance report: Axon Postgres Proxy on PostgreSQL

| | |
| --- | --- |
| Date | 17 December 2026, 22:15–23:41 UTC |
| Target | Axon Postgres Proxy 0.1.0 (commit `f340d77`), single node, on PostgreSQL 18.6 |
| Profile | `baseline`, 14 scenarios, 3 runs |
| Machine | AWS EC2 `c6id.4xlarge`, 4 CPUs and 4 GB for the proxy and its database together |
| Result | 0 errors in 3 runs; runs agree within 8.1% |

## Summary

- **Writes scale with concurrency.** One writer appends 715 events/s, 16 writers 8,906, and
  64 writers 27,782, with p99 latency at 1.5, 3.0 and 3.4 ms.
- **Batches multiply throughput.** 16 writers appending batches of 100 reach 101,947 events/s,
  at a p99 of 22 ms per batch.
- **Reads are fast.** Catching up from the start of the store runs at 217,550 events/s with one
  subscriber and 435,200 with four.
- **Live delivery takes under a millisecond.** An appended event reaches a subscriber within
  0.52 ms (p99) at 500 events/s and 0.88 ms at 2,000.
- **One recurring stall.** Appending batches of 100, the slowest batch took 1.1–2.4 s in each
  run, while p99 stayed at 22 ms.

## Objective

Record how one node of the proxy, storing to PostgreSQL, performs on a fixed and known budget
of CPU and memory, as a baseline later commits are compared with.

## System under test

| | |
| --- | --- |
| Proxy | `axon-postgres-proxy:server` (`1827d7a82a42`), built from `f340d77`, default settings |
| Durability | `AXON_POSTGRES_PROXY_APPEND_DURABILITY=deferred`: an append is confirmed once it's in PostgreSQL's write-ahead log, without waiting for the disk |
| Database | `postgres:18.6` (`8bca9649e52d`) in a container of its own |
| Context | One DCB context, deleted and created anew for every scenario |

The run reports say "commit f340d77 with uncommitted changes". The only change was the
missing, empty `perf/baselines/.gitkeep` in the machine's copy; the measured code is
`f340d77`.

## Environment

| | |
| --- | --- |
| Machine | AWS EC2 `c6id.4xlarge`, `eu-west-2a`, on demand |
| CPU | Intel Xeon Platinum 8375C @ 2.90 GHz, 8 cores, 2 threads each (16 CPUs), one socket, 54 MB L3 |
| Memory | 31.5 GB |
| Storage | Docker's data on the local NVMe instance store (885 GB, XFS) |
| System | Ubuntu 24.04, Linux 7.0.0-1021-aws, Docker 29.1.3 (overlay2) |
| Load generator | `axon-postgres-proxy-loadtest` 0.1.0, 4 worker threads, on the same machine |
| Monitoring | Prometheus, Grafana and PostgreSQL's exporter, on the same machine |
| Quiet machine | Package updates, TRIM and snap refreshes stopped; each run waited for a load average under 1.0 |

The CPU frequency governor can't be set on a virtual machine of this size.

## Configuration

Every part of the stack runs on whole cores, so no two parts share a core's threads:

| Core | CPUs | What runs there |
| --- | --- | --- |
| 0 | 0, 8 | The system: kernel, Docker, SSH |
| 1 | 1, 9 | The proxy: 2 CPUs, 2 GB |
| 2 | 2, 10 | PostgreSQL: 2 CPUs, 2 GB |
| 3, 4 | 3, 11, 4, 12 | The load generator |
| 5 | 5, 13 | Prometheus, Grafana, PostgreSQL's exporter |
| 6, 7 | 6, 14, 7, 15 | Idle |

PostgreSQL is configured as RDS's default parameter group configures an instance of its
memory (2 GB): `shared_buffers` 512 MB, `effective_cache_size` 1 GB, `maintenance_work_mem`
64 MB, `max_wal_size` 2 GB, everything else at PostgreSQL's defaults.

## Workload

Closed-loop scenarios find the highest throughput at a concurrency; open-loop ones (fixed
rate) measure the latency a client sees at a load, counting queueing behind stalls. Payloads
are 512 bytes unless stated.

| Scenario | Loop | What it does |
| --- | --- | --- |
| `append-single-1-writer` | closed | 1 writer appends one event at a time |
| `append-single-16-writers` | closed | 16 writers, one event at a time |
| `append-single-64-writers` | closed | 64 writers, one event at a time |
| `append-batch-100` | closed | 16 writers, batches of 100 events |
| `append-aggregate-16-writers` | closed | 16 writers append to aggregates of their own |
| `append-large-payload` | closed | 16 writers, 16 KB payloads |
| `append-at-1000-per-second` | open | 32 writers at 1,000 appends/s in total |
| `event-sourcing-short-history` | closed | 16 writers load an aggregate (10 events, 2,000 aggregates), then append its next event |
| `event-sourcing-long-history` | closed | The same with 200-event histories, 200 aggregates |
| `catch-up-1-subscriber` | closed | 1 subscriber reads 200,000 events from the start, over and over |
| `catch-up-4-subscribers` | closed | 4 subscribers do the same |
| `live-stream-500-per-second` | open | 8 writers append 500 events/s; 4 subscribers tail the stream |
| `live-stream-2000-per-second` | open | 32 writers append 2,000 events/s; 4 subscribers tail it |
| `tagged-append-16-writers` | closed | 16 writers read an entity's tagged events (5,000 entities), then append on the condition that none was added |

## Method

- Three runs of the profile, back to back, on one machine.
- Before every scenario the proxy and PostgreSQL are removed with their storage and started
  anew, so no scenario inherits data, caches or clean-up work from the one before.
- Each scenario warms up for 30 s, then is measured for 60 s. Only the measured window counts.
- Latencies come from HDR histograms; figures are the median of the three runs.
- **Spread** is the range of the three runs as a percentage of the median. A later result that
  differs by less than both spreads isn't a finding.

## Results

### Throughput (closed loop)

Units per second (events, or aggregates for a cycle), median of 3 runs; latency in ms.

| Scenario | Units/s | Spread | p50 | p99 | p99 range |
| --- | ---: | ---: | ---: | ---: | ---: |
| append, 1 writer | 715 | 0.4% | 1.39 | 1.53 | 1.53–1.53 |
| append, 16 writers | 8,906 | 1.2% | 2.00 | 2.99 | 2.98–3.01 |
| append, 64 writers | 27,782 | 0.6% | 2.29 | 3.44 | 3.42–3.45 |
| append, batches of 100 (per batch) | 101,947 | 7.1% | 10.62 | 21.98 | 20.48–22.89 |
| append to aggregates | 7,886 | 2.9% | 2.21 | 3.22 | 3.21–3.23 |
| append, 16 KB payload | 6,187 | 0.4% | 2.43 | 4.31 | 4.28–4.31 |
| event sourcing, short history (cycle) | 2,054 | 1.3% | 7.46 | 15.11 | 14.90–15.26 |
| event sourcing, long history (cycle) | 613 | 0.6% | 25.42 | 44.29 | 43.97–44.67 |
| catch-up, 1 subscriber (per 1,000 events) | 217,550 | 8.1% | 4.57 | 5.99 | 5.75–6.35 |
| catch-up, 4 subscribers (per 1,000 events) | 435,200 | 1.3% | 9.10 | 13.28 | 13.23–13.41 |
| tagged append (cycle) | 3,472 | 0.2% | 4.40 | 9.08 | 9.06–9.13 |

An event-sourcing cycle loads the aggregate (198,474 and 266,846 events/s read) and appends
one event. A tagged-append cycle reads 53 events on average (185,263 events/s) and appends one.

### Latency (open loop)

p99 in ms, median of 3 runs, with the range of the runs.

| Scenario | Operation | p50 | p99 |
| --- | --- | ---: | ---: |
| append at 1,000/s | append | 1.86 | 2.58 (1.89–2.59) |
| live stream at 500/s | append | 1.52 | 2.02 (1.56–2.15) |
| live stream at 500/s | deliver | 0.36 | 0.52 (0.51–0.52) |
| live stream at 2,000/s | append | 1.58 | 2.63 (2.31–2.63) |
| live stream at 2,000/s | deliver | 0.44 | 0.88 (0.85–0.89) |

### Worst cases

| Scenario | Slowest operation per run | p99 |
| --- | --- | ---: |
| append, batches of 100 | 1,281 ms, 1,099 ms, 2,390 ms | 21.98 ms |

Leaving out catch-up's full passes, which take one to two seconds by design, every other
scenario's slowest operation stayed under 70 ms. No operation failed.

### Resource use

- **The proxy held at most 18 database connections** (event sourcing, tagged append), and 4–8
  in the other scenarios.
- **The proxy's CPU and PostgreSQL's weren't recorded**: the target file has no query for them.
- **The load generator never set the pace**: its busiest scenario used 1.5 of its 4 cores
  (64 writers).

## Analysis

- **Single appends scale nearly linearly to 16 writers** (12.5× the throughput of one writer)
  and keep gaining to 64 (another 3.1×), with p99 rising only from 3.0 to 3.4 ms. The
  bottleneck at 64 writers isn't known, as the proxy's and PostgreSQL's CPU wasn't recorded.
- **Batches spread a transaction's cost over 100 events**: 11× the events of 16 single
  writers, at 7× their latency per batch.
- **The batch stall is the finding to follow up.** One batch in each run took over a second,
  while 99% finished within 23 ms. A checkpoint or a write-ahead-log segment switch under a
  large write volume are the first suspects; PostgreSQL's own metrics for the window would
  tell.
- **Live delivery stays under a millisecond** at both rates, so delivery doesn't slow as
  writes grow, within this range.
- **Long histories cost per event loaded**: 16 writers load 200-event aggregates at 266,846
  events/s, in the range of catch-up's reads, so a cycle's time follows its history's length.

## Threats to validity

- **The load generator added a millisecond or more to most operations.** It waited on a timer
  before each one and counted the wait as the target's, so append latencies and cycle times are
  too high, and closed-loop throughput is too low, most of all with one writer. Catch-up, live
  delivery and the steps within a cycle weren't timed that way. Fixed on 20 December 2026; these
  figures don't compare with later runs.
- **The split is fixed.** The proxy and PostgreSQL get two CPUs each and can't lend each other
  idle time.
- **No network.** Client, proxy and database share one machine, so latencies are lower than
  across a network, and the hop to PostgreSQL costs only loopback.
- **Shared hardware.** All parts share the L3 cache, memory bandwidth and the NVMe disk, and
  the host's other tenants affect the CPU frequency.
- **One machine, one day.** Absolute figures hold for this instance type only: two threads per
  core make 4 CPUs two cores here.
- **Durability.** With `deferred`, a power loss can lose the last moments of writes. The
  default, `flushed`, waits for the disk and would give lower write figures.

## How to reproduce

On a Linux machine with Docker, 10 CPUs to pin and a commit of this repository:

```bash
docker build -f docker/Dockerfile --target server -t axon-postgres-proxy:server .
cargo build --release -p axon-postgres-proxy-loadtest

PERF_TARGET_CPUSET=1,9 PERF_DATABASE_CPUSET=2,10 PERF_LOADTEST_CPUSET=3,11,4,12 \
  PERF_MONITOR_CPUSET=5,13 PERF_AXON_POSTGRES_PROXY_DURABILITY=deferred \
  perf/run.sh axon-postgres-proxy baseline 3

python3 -I perf/compare.py perf/baselines/axon-postgres-proxy-baseline-summary-20261217-234131.md \
  perf/baselines/axon-postgres-proxy-baseline-summary-<new>.md
```

The CPU sets are this machine's: choose whole cores on another (`lscpu -e`).

## Raw data

In `perf/baselines/`, each run as JSON (every figure and setting) and Markdown:

- [Summary of the 3 runs](../baselines/axon-postgres-proxy-baseline-summary-20261217-234131.md)
- Runs: [1](../baselines/axon-postgres-proxy-baseline-20261217-221522.md),
  [2](../baselines/axon-postgres-proxy-baseline-20261217-224454.md),
  [3](../baselines/axon-postgres-proxy-baseline-20261217-231436.md)
