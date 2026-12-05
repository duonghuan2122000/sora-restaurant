use app::events::{BroadcastSpikeImmediate, BroadcastSpikeQueued};
use laravel::broadcast;
use laravel::testing::prelude::*;

#[laravel::test]
async fn queued_spike_event_broadcasts_on_spike_channel(_app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();

    BroadcastSpikeQueued {
        message: "queued".into(),
    }
    .dispatch()
    .await?;

    broadcasts.assert_broadcasted_where::<BroadcastSpikeQueued>(|event| {
        event.channels == ["spike.reverb"] && event.payload["message"] == "queued"
    });
    Ok(())
}

#[laravel::test]
async fn immediate_spike_event_broadcasts_on_spike_channel(_app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();

    BroadcastSpikeImmediate {
        message: "immediate".into(),
    }
    .dispatch()
    .await?;

    broadcasts.assert_broadcasted_where::<BroadcastSpikeImmediate>(|event| {
        event.channels == ["spike.reverb"] && event.payload["message"] == "immediate"
    });
    Ok(())
}

#[laravel::test]
async fn spike_route_dispatches_queued_broadcast(app: Application) {
    let broadcasts = broadcast::fake();

    app.post("/api/realtime/spike/queued").await.assert_no_content();

    broadcasts.assert_broadcasted::<BroadcastSpikeQueued>();
}
