//! The workloads a scenario can run.

mod append;
mod catch_up;
mod event_sourcing;
mod live_stream;
mod tagged_append;

use std::sync::Arc;
use std::time::{Duration, Instant};

use axon_postgres_proxy_frontend::proto::compat::ERROR_CODE_METADATA_KEY;
use axon_postgres_proxy_frontend::proto::grpc::SerializedObject;
use axon_postgres_proxy_frontend::proto::grpc::event::Event;
use axon_postgres_proxy_frontend::proto::grpc::event::event_store_client::EventStoreClient;

use crate::Error;
use crate::config::Workload;
use crate::stats::Stats;
use crate::target::{Connection, Server};

/// Connections a scenario opens at most, however many workers share them.
///
/// HTTP/2 multiplexes many calls over one connection, but a single connection also caps
/// throughput at what one server-side connection handler manages; a handful spreads load
/// the way a small fleet of application instances would.
const MAX_CONNECTIONS: usize = 8;

/// Events per append while pre-loading a context.
const PRELOAD_BATCH: usize = 500;

/// What a workload needs to run: where to send load and where to record measurements.
pub(crate) struct Run<'a> {
    pub(crate) server: &'a Server,
    pub(crate) context: &'a str,
    pub(crate) stats: Arc<Stats>,
    /// When load starts. Measuring starts after the warm-up that follows.
    pub(crate) started: Instant,
}

impl Run<'_> {
    /// Opens the connections for `workers` workers.
    async fn connections(&self, workers: usize) -> Result<Vec<Connection>, Error> {
        self.server.connect(self.context, workers.min(MAX_CONNECTIONS)).await
    }
}

/// Paces a worker's operations and tells it when to stop.
#[derive(Clone)]
pub(crate) struct Pace {
    stats: Arc<Stats>,
    started: Instant,
    /// Operations per second across all workers, or `None` to run as fast as possible.
    rate: Option<f64>,
}

impl Pace {
    pub(crate) fn new(run: &Run<'_>, rate: Option<f64>) -> Self {
        Self {
            stats: Arc::clone(&run.stats),
            started: run.started,
            rate,
        }
    }

    /// Waits for the next operation's turn and returns when it was due, or `None` once the
    /// scenario is over.
    ///
    /// At a fixed rate, operations are due at evenly spaced instants regardless of how long
    /// earlier ones took. Latency is measured from the due instant, so time an operation
    /// spends waiting behind a slow one counts against it instead of going unseen.
    #[allow(clippy::cast_precision_loss, reason = "operation counts stay far below 2^53")]
    pub(crate) async fn next(&self) -> Option<Instant> {
        let due = match self.rate {
            Some(rate) => self.started + Duration::from_secs_f64(self.stats.issue() as f64 / rate),
            None => Instant::now(),
        };
        if due >= self.stats.until() {
            return None;
        }
        tokio::time::sleep_until(due.into()).await;
        Some(due)
    }
}

/// Returns the code under which a failed call is counted.
pub(crate) fn error_code(status: &tonic::Status) -> String {
    status
        .metadata()
        .get(ERROR_CODE_METADATA_KEY)
        .and_then(|code| code.to_str().ok())
        .map_or_else(|| format!("{:?}", status.code()), str::to_owned)
}

/// Builds an event with a payload of `payload_bytes` bytes.
pub(crate) fn event(identifier: String, payload_bytes: usize) -> Event {
    Event {
        message_identifier: identifier,
        timestamp: now_millis(),
        payload: Some(SerializedObject {
            r#type: "loadtest.Event".to_owned(),
            revision: "1".to_owned(),
            data: vec![b'x'; payload_bytes],
        }),
        ..Event::default()
    }
}

/// Builds an event of an aggregate.
pub(crate) fn aggregate_event(aggregate: &str, sequence: i64, payload_bytes: usize) -> Event {
    Event {
        aggregate_identifier: aggregate.to_owned(),
        aggregate_sequence_number: sequence,
        aggregate_type: "loadtest.Aggregate".to_owned(),
        ..event(format!("{aggregate}-{sequence}"), payload_bytes)
    }
}

pub(crate) fn now_millis() -> i64 {
    let elapsed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
}

/// Appends `events` built by `build`, in large batches over several connections, without
/// measuring. Used to give a context its starting contents.
async fn preload(
    run: &Run<'_>,
    events: usize,
    build: impl Fn(usize) -> Event + Send + Sync + 'static,
) -> Result<(), Error> {
    let connections = run.connections(MAX_CONNECTIONS).await?;
    let build = Arc::new(build);
    let mut loaders = tokio::task::JoinSet::new();
    // Each loader takes every n-th batch, so batches of one loader never overlap another's.
    for (loader, connection) in connections.iter().cloned().enumerate() {
        let build = Arc::clone(&build);
        let loaders_count = connections.len();
        loaders.spawn(async move {
            let mut store = EventStoreClient::new(connection);
            let mut first = loader * PRELOAD_BATCH;
            while first < events {
                let batch: Vec<Event> = (first..events.min(first + PRELOAD_BATCH))
                    .map(|index| build(index))
                    .collect();
                store.append_event(tokio_stream::iter(batch)).await?;
                first += loaders_count * PRELOAD_BATCH;
            }
            Ok::<(), tonic::Status>(())
        });
    }
    while let Some(loaded) = loaders.join_next().await {
        loaded.map_err(|error| Error::Workload(error.to_string()))??;
    }
    Ok(())
}

/// Waits for every worker and fails if one of them panicked.
async fn join(mut workers: tokio::task::JoinSet<()>) -> Result<(), Error> {
    while let Some(ended) = workers.join_next().await {
        ended.map_err(|error| Error::Workload(error.to_string()))?;
    }
    Ok(())
}

/// Seconds a workload needs before load starts, to give the context its starting contents.
/// The measuring window is counted from after it.
pub(crate) async fn prepare(workload: &Workload, run: &Run<'_>) -> Result<(), Error> {
    match workload {
        Workload::EventSourcing(parameters) => event_sourcing::prepare(parameters, run).await,
        Workload::CatchUp(parameters) => catch_up::prepare(parameters, run).await,
        Workload::Append(_) | Workload::LiveStream(_) | Workload::TaggedAppend(_) => Ok(()),
    }
}

/// Runs a workload until the scenario's measuring window ends.
pub(crate) async fn run(workload: &Workload, run: &Run<'_>) -> Result<(), Error> {
    match workload {
        Workload::Append(parameters) => append::run(parameters, run).await,
        Workload::EventSourcing(parameters) => event_sourcing::run(parameters, run).await,
        Workload::CatchUp(parameters) => catch_up::run(parameters, run).await,
        Workload::LiveStream(parameters) => live_stream::run(parameters, run).await,
        Workload::TaggedAppend(parameters) => tagged_append::run(parameters, run).await,
    }
}
