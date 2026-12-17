//! A node asked to stop reports that it does not serve before it stops taking calls.
//!
//! Runs a development server (Turso, in memory), so it needs no Docker.

use std::net::{Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

use axon_postgres_proxy_server::{
    Access, ClientSettings, Config, Database, Durability, LeaderSettings, ProcessorSettings, Tls,
};
use serde_json::Value;
use tonic::transport::Channel;
use tonic_health::pb::HealthCheckRequest;
use tonic_health::pb::health_check_response::ServingStatus;
use tonic_health::pb::health_client::HealthClient;

/// How long the node reports that it does not serve before it stops.
const SHUTDOWN_DELAY: Duration = Duration::from_secs(2);

fn config() -> Config {
    let any_port = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    Config {
        database: Database::Embedded { path: None },
        grpc_addr: any_port,
        http_addr: any_port,
        metrics_addr: any_port,
        node_name: "stopping".to_owned(),
        host_name: "localhost".to_owned(),
        internal_host_name: "localhost".to_owned(),
        internal_grpc_port: None,
        access: Access::open(),
        tls: Tls::default(),
        sso: None,
        processors: ProcessorSettings::default(),
        leaders: LeaderSettings::default(),
        clients: ClientSettings::default(),
        append_durability: Durability::Flushed,
        reclaim: axon_postgres_proxy_server::ReclaimSettings::default(),
        shutdown_delay: SHUTDOWN_DELAY,
    }
}

/// Waits until the node's `GET /health` answers with `status`, and returns its report.
async fn health_until(base: &str, status: u16) -> Value {
    for _ in 0..100 {
        if let Ok(answer) = reqwest::get(format!("{base}/health")).await
            && answer.status().as_u16() == status
        {
            return answer.json().await.expect("the health is JSON");
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the health endpoint never answered {status}");
}

/// Waits until the gRPC health service reports the whole node as `wanted`.
async fn grpc_health_until(client: &mut HealthClient<Channel>, wanted: ServingStatus) {
    for _ in 0..100 {
        let request = HealthCheckRequest { service: String::new() };
        if client
            .check(request)
            .await
            .expect("the gRPC health service answers")
            .into_inner()
            .status()
            == wanted
        {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the gRPC health service never reported {wanted:?}");
}

#[tokio::test]
async fn a_stopping_node_reports_that_it_does_not_serve_before_it_stops() {
    axon_postgres_proxy_server::security::tls::install_default_provider();
    let running = axon_postgres_proxy_server::start(config())
        .await
        .expect("the server starts");
    let base = format!("http://{}", running.http_addr);
    let channel = Channel::from_shared(format!("http://{}", running.grpc_addr))
        .unwrap()
        .connect()
        .await
        .unwrap();
    let mut client = HealthClient::new(channel);
    health_until(&base, 200).await;
    grpc_health_until(&mut client, ServingStatus::Serving).await;

    let asked = Instant::now();
    running.stop();
    let report = health_until(&base, 503).await;
    let node = report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|check| check["name"] == "node")
        .expect("the report has the node's own check");
    assert_eq!(
        (node["status"].as_str(), node["detail"].as_str()),
        (Some("NOT_SERVING"), Some("stopping"))
    );
    grpc_health_until(&mut client, ServingStatus::NotServing).await;
    assert!(
        asked.elapsed() < SHUTDOWN_DELAY,
        "the node still takes calls while it says so"
    );

    running.wait().await.expect("the server stops cleanly");
    assert!(asked.elapsed() >= SHUTDOWN_DELAY, "the node stops only after the delay");
}
