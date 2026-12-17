//! What a scenario measures: latency distributions, throughput, and errors per operation.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use hdrhistogram::Histogram;
use metrics::{counter, histogram};
use serde::Serialize;

/// Longest latency a histogram distinguishes, in microseconds. Anything slower counts as this.
const MAX_LATENCY_MICROS: u64 = 120_000_000;

/// Significant decimal digits kept by the latency histograms.
///
/// Three digits bound the error of every reported percentile to 0.1 % of its value.
const SIGNIFICANT_DIGITS: u8 = 3;

/// The measurements of one kind of operation.
struct Operation {
    latency: Histogram<u64>,
    /// Units of work done by successful operations, such as events appended.
    units: u64,
    errors: BTreeMap<String, u64>,
}

impl Operation {
    fn new() -> Self {
        let latency = Histogram::new_with_bounds(1, MAX_LATENCY_MICROS, SIGNIFICANT_DIGITS)
            .unwrap_or_else(|_| unreachable!("the histogram bounds are valid constants"));
        Self {
            latency,
            units: 0,
            errors: BTreeMap::new(),
        }
    }
}

/// Collects the measurements of one scenario.
///
/// Everything is always exported as live metrics; only what happens inside the measuring
/// window is kept for the report.
pub(crate) struct Stats {
    scenario: String,
    measure_from: Instant,
    measure_until: Instant,
    operations: Mutex<BTreeMap<&'static str, Operation>>,
    /// Operations started so far, for pacing at a fixed rate.
    issued: AtomicU64,
}

impl Stats {
    /// Creates the collector for a scenario measured from `measure_from` to `measure_until`.
    pub(crate) fn new(scenario: &str, measure_from: Instant, measure_until: Instant) -> Self {
        Self {
            scenario: scenario.to_owned(),
            measure_from,
            measure_until,
            operations: Mutex::new(BTreeMap::new()),
            issued: AtomicU64::new(0),
        }
    }

    /// Returns the instant the measuring window ends, which is when workers stop.
    pub(crate) fn until(&self) -> Instant {
        self.measure_until
    }

    /// Returns the ordinal of the next operation, for pacing.
    pub(crate) fn issue(&self) -> u64 {
        self.issued.fetch_add(1, Ordering::Relaxed)
    }

    fn measuring(&self, at: Instant) -> bool {
        at >= self.measure_from && at < self.measure_until
    }

    /// Records a successful operation that took `latency` and did `units` units of work.
    pub(crate) fn succeeded(&self, operation: &'static str, latency: Duration, units: u64) {
        let labels = [("scenario", self.scenario.clone()), ("operation", operation.to_owned())];
        histogram!("loadtest_operation_duration_seconds", &labels).record(latency.as_secs_f64());
        counter!("loadtest_units_total", &labels).increment(units);
        counter!("loadtest_operations_total", &outcome(&self.scenario, operation, "ok")).increment(1);
        if self.measuring(Instant::now()) {
            let micros = u64::try_from(latency.as_micros())
                .unwrap_or(u64::MAX)
                .clamp(1, MAX_LATENCY_MICROS);
            let mut operations = self.operations.lock().unwrap_or_else(PoisonError::into_inner);
            let entry = operations.entry(operation).or_insert_with(Operation::new);
            // The value was clamped to the histogram's bounds, so recording cannot fail.
            let _recorded = entry.latency.record(micros);
            entry.units += units;
        }
    }

    /// Records a failed operation under its error code.
    pub(crate) fn failed(&self, operation: &'static str, code: &str) {
        counter!("loadtest_operations_total", &outcome(&self.scenario, operation, code)).increment(1);
        if self.measuring(Instant::now()) {
            let mut operations = self.operations.lock().unwrap_or_else(PoisonError::into_inner);
            let entry = operations.entry(operation).or_insert_with(Operation::new);
            *entry.errors.entry(code.to_owned()).or_default() += 1;
        }
    }

    /// Summarizes what was measured over `measured`, the length of the measuring window.
    #[allow(clippy::cast_precision_loss, reason = "counts and microseconds stay far below 2^53")]
    pub(crate) fn summarize(&self, measured: Duration) -> Vec<OperationSummary> {
        let seconds = measured.as_secs_f64().max(f64::EPSILON);
        let operations = self.operations.lock().unwrap_or_else(PoisonError::into_inner);
        operations
            .iter()
            .map(|(name, operation)| {
                let millis = |micros: u64| micros as f64 / 1000.0;
                let count = operation.latency.len();
                OperationSummary {
                    operation: (*name).to_owned(),
                    count,
                    per_second: count as f64 / seconds,
                    units: operation.units,
                    units_per_second: operation.units as f64 / seconds,
                    errors: operation.errors.clone(),
                    latency_ms: Latency {
                        mean: operation.latency.mean() / 1000.0,
                        p50: millis(operation.latency.value_at_quantile(0.50)),
                        p90: millis(operation.latency.value_at_quantile(0.90)),
                        p99: millis(operation.latency.value_at_quantile(0.99)),
                        p999: millis(operation.latency.value_at_quantile(0.999)),
                        max: millis(operation.latency.max()),
                    },
                }
            })
            .collect()
    }
}

fn outcome(scenario: &str, operation: &str, outcome: &str) -> [(&'static str, String); 3] {
    [
        ("scenario", scenario.to_owned()),
        ("operation", operation.to_owned()),
        ("outcome", outcome.to_owned()),
    ]
}

/// Latency percentiles in milliseconds.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Latency {
    pub(crate) mean: f64,
    pub(crate) p50: f64,
    pub(crate) p90: f64,
    pub(crate) p99: f64,
    pub(crate) p999: f64,
    pub(crate) max: f64,
}

/// What was measured for one kind of operation in a scenario.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct OperationSummary {
    /// Name of the operation.
    pub(crate) operation: String,
    /// Successful operations inside the measuring window.
    pub(crate) count: u64,
    /// Successful operations per second.
    pub(crate) per_second: f64,
    /// Units of work done, such as events appended or delivered.
    pub(crate) units: u64,
    /// Units of work per second.
    pub(crate) units_per_second: f64,
    /// Failed operations by error code.
    pub(crate) errors: BTreeMap<String, u64>,
    /// Latency of the successful operations.
    pub(crate) latency_ms: Latency,
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::Stats;

    #[test]
    fn only_the_measuring_window_reaches_the_summary() {
        let now = Instant::now();
        let warming = Stats::new("s", now + Duration::from_secs(60), now + Duration::from_secs(120));
        warming.succeeded("append", Duration::from_millis(5), 10);
        assert!(
            warming.summarize(Duration::from_secs(60)).is_empty(),
            "warm-up is not reported"
        );

        let measuring = Stats::new("s", now, now + Duration::from_secs(60));
        for millis in 1..=100 {
            measuring.succeeded("append", Duration::from_millis(millis), 2);
        }
        measuring.failed("append", "OUT_OF_RANGE");
        let summary = &measuring.summarize(Duration::from_secs(10))[0];
        assert_eq!(
            (summary.count, summary.units, summary.errors["OUT_OF_RANGE"]),
            (100, 200, 1)
        );
        assert!((summary.per_second - 10.0).abs() < 1e-9);
        assert!(
            (summary.latency_ms.p50 - 50.0).abs() < 1.0,
            "{}",
            summary.latency_ms.p50
        );
        assert!(
            (summary.latency_ms.p99 - 99.0).abs() < 1.0,
            "{}",
            summary.latency_ms.p99
        );
        assert!(
            (summary.latency_ms.max - 100.0).abs() < 1.0,
            "{}",
            summary.latency_ms.max
        );
    }
}
