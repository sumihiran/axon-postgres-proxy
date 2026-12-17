//! The outcome of a run: a JSON document for tools and a Markdown summary for people.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Serialize;

use crate::config::{Scenario, Target};
use crate::stats::OperationSummary;

/// Everything a run measured, with what is needed to reproduce and compare it.
#[derive(Debug, Serialize)]
pub(crate) struct Report {
    /// Version of the report's layout, raised when fields change meaning.
    pub(crate) format: u32,
    /// When the run started, in UTC.
    pub(crate) started_at: String,
    /// What the run was told about its conditions, such as the image under test.
    pub(crate) conditions: BTreeMap<String, String>,
    pub(crate) target: TargetInfo,
    pub(crate) environment: Environment,
    pub(crate) profile: ProfileInfo,
    pub(crate) scenarios: Vec<ScenarioReport>,
}

#[derive(Debug, Serialize)]
pub(crate) struct TargetInfo {
    pub(crate) name: String,
    pub(crate) description: String,
    /// Version the target reported about itself.
    pub(crate) version: String,
    pub(crate) nodes: usize,
}

impl TargetInfo {
    pub(crate) fn new(target: &Target, version: String) -> Self {
        Self {
            name: target.name.clone(),
            description: target.description.clone(),
            version,
            nodes: target.grpc.len(),
        }
    }
}

/// Where the load generator ran. Results from different environments are not comparable.
#[derive(Debug, Serialize)]
pub(crate) struct Environment {
    pub(crate) os: &'static str,
    pub(crate) architecture: &'static str,
    pub(crate) logical_cpus: usize,
    pub(crate) cpu_model: String,
    pub(crate) memory_mib: u64,
    pub(crate) kernel: String,
    /// The CPUs the load generator was allowed to run on, as the kernel lists them.
    pub(crate) allowed_cpus: String,
    /// The threads the load ran on, which is fewer than the machine's CPUs.
    pub(crate) worker_threads: usize,
    pub(crate) load_generator: &'static str,
}

impl Environment {
    pub(crate) fn detect() -> Self {
        Self {
            os: std::env::consts::OS,
            architecture: std::env::consts::ARCH,
            // Counted from the machine, not from what this process may run on.
            logical_cpus: std::fs::read_to_string("/proc/cpuinfo").map_or(0, |cpus| {
                cpus.lines().filter(|line| line.starts_with("processor")).count()
            }),
            cpu_model: field("/proc/cpuinfo", "model name").unwrap_or_else(unknown),
            memory_mib: field("/proc/meminfo", "MemTotal")
                .and_then(|total| total.split_whitespace().next()?.parse::<u64>().ok())
                .map_or(0, |kib| kib / 1024),
            kernel: std::fs::read_to_string("/proc/sys/kernel/osrelease")
                .map_or_else(|_| unknown(), |release| release.trim().to_owned()),
            allowed_cpus: field("/proc/self/status", "Cpus_allowed_list").unwrap_or_else(unknown),
            worker_threads: crate::WORKER_THREADS,
            load_generator: concat!("axon-postgres-proxy-loadtest ", env!("CARGO_PKG_VERSION")),
        }
    }
}

fn unknown() -> String {
    "unknown".to_owned()
}

/// Returns the value of the first `name: value` line of a file under `/proc`.
fn field(path: &str, name: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    text.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        (key.trim() == name).then(|| value.trim().to_owned())
    })
}

#[derive(Debug, Serialize)]
pub(crate) struct ProfileInfo {
    pub(crate) name: String,
    pub(crate) warmup_seconds: u64,
    pub(crate) measure_seconds: u64,
}

/// What one scenario measured.
#[derive(Debug, Serialize)]
pub(crate) struct ScenarioReport {
    /// The scenario as configured, so the report says exactly what was run.
    pub(crate) scenario: Scenario,
    pub(crate) operations: Vec<OperationSummary>,
    /// The target's resource use over the measuring window, by label, where it could be read.
    pub(crate) resources: BTreeMap<String, f64>,
}

impl Report {
    /// Renders the title and the table of what was run, where, and under which conditions.
    fn heading(&self) -> String {
        let mut text = String::new();
        // Writing to a `String` cannot fail.
        let _ = writeln!(text, "# Performance baseline: {}\n", self.target.name);
        let _ = writeln!(text, "| | |\n| --- | --- |");
        let _ = writeln!(text, "| Target | {} |", self.target.description);
        let _ = writeln!(text, "| Target version | {} |", self.target.version);
        let _ = writeln!(text, "| Nodes | {} |", self.target.nodes);
        let _ = writeln!(text, "| Started | {} |", self.started_at);
        let _ = writeln!(
            text,
            "| Profile | {} ({} s warm-up, {} s measured per scenario) |",
            self.profile.name, self.profile.warmup_seconds, self.profile.measure_seconds
        );
        let _ = writeln!(
            text,
            "| Load generator | {}, {} worker threads on CPUs {} |",
            self.environment.load_generator, self.environment.worker_threads, self.environment.allowed_cpus
        );
        let _ = writeln!(
            text,
            "| Machine | {}, {} logical CPUs, {} MiB, {}/{} {} |",
            self.environment.cpu_model,
            self.environment.logical_cpus,
            self.environment.memory_mib,
            self.environment.os,
            self.environment.architecture,
            self.environment.kernel
        );
        for (name, value) in &self.conditions {
            let _ = writeln!(text, "| {name} | {value} |");
        }
        text.push('\n');
        text
    }

    /// Renders the report as a Markdown summary.
    pub(crate) fn markdown(&self) -> String {
        let mut text = self.heading();
        let _ = writeln!(
            text,
            "Latencies are in milliseconds. For scenarios with a fixed rate they are measured from when \
             an operation was due, so they include any time it waited behind earlier ones.\n"
        );

        let _ = writeln!(
            text,
            "| Scenario | Operation | ops/s | units/s | p50 | p90 | p99 | p99.9 | max | errors |"
        );
        let _ = writeln!(
            text,
            "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
        );
        for scenario in &self.scenarios {
            for operation in &scenario.operations {
                let errors: u64 = operation.errors.values().sum();
                let latency = &operation.latency_ms;
                let _ = writeln!(
                    text,
                    "| {} | {} | {:.0} | {:.0} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {} |",
                    scenario.scenario.name,
                    operation.operation,
                    operation.per_second,
                    operation.units_per_second,
                    latency.p50,
                    latency.p90,
                    latency.p99,
                    latency.p999,
                    latency.max,
                    errors
                );
            }
        }

        if self.scenarios.iter().any(|scenario| !scenario.resources.is_empty()) {
            let labels: Vec<&String> = self
                .scenarios
                .iter()
                .flat_map(|scenario| scenario.resources.keys())
                .collect();
            let mut labels: Vec<&String> = labels
                .into_iter()
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect();
            labels.sort();
            let _ = writeln!(text, "\n## Resource use while measuring\n");
            let _ = writeln!(
                text,
                "| Scenario | {} |",
                labels
                    .iter()
                    .map(|label| label.as_str())
                    .collect::<Vec<_>>()
                    .join(" | ")
            );
            let _ = writeln!(text, "| --- |{}", " ---: |".repeat(labels.len()));
            for scenario in &self.scenarios {
                let cells: Vec<String> = labels
                    .iter()
                    .map(|label| {
                        scenario
                            .resources
                            .get(*label)
                            .map_or_else(|| "–".to_owned(), |value| format!("{value:.2}"))
                    })
                    .collect();
                let _ = writeln!(text, "| {} | {} |", scenario.scenario.name, cells.join(" | "));
            }
        }

        let _ = writeln!(text, "\n## Scenarios\n");
        for scenario in &self.scenarios {
            let parameters = toml::to_string(&scenario.scenario).unwrap_or_default();
            let _ = writeln!(text, "### {}\n\n```toml\n{}```\n", scenario.scenario.name, parameters);
        }
        text
    }
}
