//! Sự kiện thử cho spike N-03: kiểm chứng đường API → queue → Reverb.
use laravel::event::Event;
use serde::Serialize;

#[derive(Event, Serialize)]
#[event(broadcast(public = "spike.reverb"))]
pub struct BroadcastSpikeQueued {
    pub message: String,
}

#[derive(Event, Serialize)]
#[event(broadcast(public = "spike.reverb", immediately))]
pub struct BroadcastSpikeImmediate {
    pub message: String,
}
