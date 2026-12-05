use laravel::prelude::*;

use crate::events::{BroadcastSpikeImmediate, BroadcastSpikeQueued};

/// Route của làn RT — Thời gian thực.
pub fn routes(route: &mut Router) {
    route.post("/realtime/spike/queued", spike_queued);
    route.post("/realtime/spike/immediate", spike_immediate);
}

/// Route thử N-03 (tạm, chưa có xác thực) — gỡ trước khi lên production.
async fn spike_queued() -> laravel::Result<StatusCode> {
    BroadcastSpikeQueued {
        message: "queued".into(),
    }
    .dispatch()
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn spike_immediate() -> laravel::Result<StatusCode> {
    BroadcastSpikeImmediate {
        message: "immediate".into(),
    }
    .dispatch()
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
