//! Writers read the tagged events of an entity and append on the condition that none was
//! added in between.

use axon_postgres_proxy_frontend::proto::grpc::event::dcb::dcb_event_store_client::DcbEventStoreClient;
use axon_postgres_proxy_frontend::proto::grpc::event::dcb::source_events_response::Result as Sourced;
use axon_postgres_proxy_frontend::proto::grpc::event::dcb::{
    AppendEventsRequest, ConsistencyCondition, Criterion, Event, SourceEventsRequest, Tag, TaggedEvent,
    TagsAndNamesCriterion,
};
use tokio_stream::StreamExt as _;

use super::{Pace, Run, error_code, join, now_millis};
use crate::Error;
use crate::config::TaggedAppend;

pub(crate) async fn run(parameters: &TaggedAppend, run: &Run<'_>) -> Result<(), Error> {
    let connections = run.connections(parameters.writers).await?;
    let pace = Pace::new(run, parameters.rate);
    let mut writers = tokio::task::JoinSet::new();
    for writer in 0..parameters.writers {
        let mut store = DcbEventStoreClient::new(connections[writer % connections.len()].clone());
        let (pace, stats, parameters) = (pace.clone(), std::sync::Arc::clone(&run.stats), parameters.clone());
        writers.spawn(async move {
            // A writer cycles through the entities that are its own, so conditions are
            // expected to hold; a violated one is counted as an error.
            let own: Vec<usize> = (writer..parameters.entities).step_by(parameters.writers).collect();
            let (mut turn, mut appended) = (0, 0_u64);
            while let Some(due) = pace.next().await {
                let Some(entity) = own.get(turn % own.len().max(1)) else {
                    return;
                };
                turn += 1;
                let tag = Tag {
                    key: b"entity".to_vec(),
                    value: entity.to_string().into_bytes(),
                };
                let criterion = Criterion {
                    tags_and_names: Some(TagsAndNamesCriterion {
                        name: Vec::new(),
                        tag: vec![tag.clone()],
                    }),
                };

                let source_started = std::time::Instant::now();
                let request = SourceEventsRequest {
                    from_sequence: 0,
                    criterion: vec![criterion.clone()],
                };
                let sourced = async {
                    let mut replies = store.source(request).await?.into_inner();
                    let (mut events, mut marker) = (0_u64, 0);
                    while let Some(reply) = replies.next().await {
                        match reply?.result {
                            Some(Sourced::Event(_)) => events += 1,
                            Some(Sourced::ConsistencyMarker(value)) => marker = value,
                            None => {}
                        }
                    }
                    Ok::<(u64, i64), tonic::Status>((events, marker))
                }
                .await;
                let marker = match sourced {
                    Ok((events, marker)) => {
                        stats.succeeded("source", source_started.elapsed(), events);
                        marker
                    }
                    Err(status) => {
                        stats.failed("source", &error_code(&status));
                        continue;
                    }
                };

                appended += 1;
                let append_started = std::time::Instant::now();
                let request = AppendEventsRequest {
                    condition: Some(ConsistencyCondition {
                        consistency_marker: marker,
                        criterion: vec![criterion],
                    }),
                    event: vec![TaggedEvent {
                        event: Some(Event {
                            identifier: format!("w{writer}-{appended}"),
                            timestamp: now_millis(),
                            name: "loadtest.Changed".to_owned(),
                            version: "1".to_owned(),
                            payload: vec![b'x'; parameters.payload_bytes],
                            ..Event::default()
                        }),
                        tag: vec![tag],
                    }],
                };
                match store.append(tokio_stream::iter(vec![request])).await {
                    Ok(_) => {
                        stats.succeeded("append", append_started.elapsed(), 1);
                        stats.succeeded("cycle", due.elapsed(), 1);
                    }
                    Err(status) => stats.failed("append", &error_code(&status)),
                }
            }
        });
    }
    join(writers).await
}
