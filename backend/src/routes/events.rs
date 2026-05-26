// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
};
use futures_util::stream::Stream;
use std::convert::Infallible;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::error::AppError;
use crate::AppState;

/// Maximum number of concurrent SSE connections.
const MAX_SSE_CONNECTIONS: usize = 200;

/// Global counter of active SSE connections.
static ACTIVE_SSE_CONNECTIONS: AtomicUsize = AtomicUsize::new(0);

/// SSE endpoint that streams real-time events to authenticated clients.
///
/// Events are pushed via the broadcast channel in AppState. Keepalive
/// comments are sent every 15 seconds to prevent proxy timeouts.
/// Rejects new connections when the limit is reached.
pub async fn sse_stream(
    State(state): State<AppState>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, AppError> {
    let current = ACTIVE_SSE_CONNECTIONS.load(Ordering::Relaxed);
    if current >= MAX_SSE_CONNECTIONS {
        return Err(AppError::TooManyRequests(
            "Too many SSE connections. Please try again later.".to_string(),
        ));
    }

    ACTIVE_SSE_CONNECTIONS.fetch_add(1, Ordering::Relaxed);
    let mut rx = state.event_tx.subscribe();

    let stream = async_stream::stream! {
        // Guard: decrement on stream end
        scopeguard::defer! {
            ACTIVE_SSE_CONNECTIONS.fetch_sub(1, Ordering::Relaxed);
        }

        loop {
            match rx.recv().await {
                Ok(event) => {
                    let data = serde_json::to_string(&event).unwrap_or_default();
                    yield Ok(Event::default().data(data));
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                    tracing::warn!("SSE client lagged, missed {} events", n);
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                    break;
                }
            }
        }
    };

    Ok(Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(std::time::Duration::from_secs(15))
            .text("keepalive"),
    ))
}
