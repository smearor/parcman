//! The bridge task: connect, report the surface, forward events.

use crate::TangibleMessage;
use async_channel::Receiver;
use async_channel::Sender;
use futures_lite::StreamExt;
use smearor_commons_geometry::Millimeters;
use smearor_commons_geometry::Vec2;
use std::thread;
use std::time::Duration;
use tangible_objects_client::ClientError;
use tangible_objects_client::Endpoint;
use tangible_objects_client::GraphQLClient;
use tangible_objects_model::Calibration;
use tangible_objects_model::DeviceInfo;
use tangible_objects_model::EventKind;
use tangible_objects_model::TangibleEvent;
use tokio::runtime::Builder;
use tokio::time::sleep;
use tracing::debug;
use tracing::error;
use tracing::info;
use tracing::warn;

/// How many messages the channel buffers before the producer blocks.
const CHANNEL_CAPACITY: usize = 128;

/// Delay between reconnect attempts after a lost connection.
const RECONNECT_DELAY: Duration = Duration::from_secs(3);

/// Starts the bridge on a dedicated background thread and returns the
/// receiving half the GUI polls. The task runs until the receiver is
/// dropped; a dead channel ends it silently.
pub fn spawn(endpoint: Endpoint) -> Receiver<TangibleMessage> {
    let (sender, receiver) = async_channel::bounded(CHANNEL_CAPACITY);
    match thread::Builder::new()
        .name("parcman-tangibles".to_string())
        .spawn(move || match Builder::new_current_thread().enable_all().build() {
            Ok(runtime) => runtime.block_on(run(endpoint, sender)),
            Err(error) => error!(%error, "tokio runtime failed to build - tangibles disabled"),
        }) {
        Ok(_) => receiver,
        Err(error) => {
            error!(%error, "tangibles thread failed to spawn");
            receiver
        }
    }
}

/// The reconnect loop: a session ends on a dropped stream or a client
/// error, `Offline` is reported once per outage, then the next
/// attempt waits [`RECONNECT_DELAY`].
async fn run(endpoint: Endpoint, sender: Sender<TangibleMessage>) {
    loop {
        match session(&endpoint, &sender).await {
            Ok(()) => info!("tangible event stream ended - reconnecting"),
            Err(error) => warn!(%error, "tangible daemon session failed"),
        }
        if sender.send(TangibleMessage::Offline).await.is_err() {
            debug!("receiver dropped - tangibles task exits");
            return;
        }
        sleep(RECONNECT_DELAY).await;
    }
}

/// One daemon session: connect, push the calibrated surface size and
/// forward `tangibleEvents` until the stream ends or errors.
async fn session(endpoint: &Endpoint, sender: &Sender<TangibleMessage>) -> Result<(), ClientError> {
    let client = GraphQLClient::new(endpoint.clone())?;
    if let Some(info) = client.device_info().await?
        && let Some(size) = surface_size(&info)
    {
        sender.send(TangibleMessage::Surface { size }).await.ok();
    }
    let mut stream = client.tangible_events(None).await?;
    while let Some(event) = stream.next().await {
        let event = event?;
        if !forward(&event, sender).await {
            return Ok(());
        }
    }
    Ok(())
}

/// Maps one daemon event onto a channel message - returns `false`
/// when the receiver is gone and the session should end.
async fn forward(event: &TangibleEvent, sender: &Sender<TangibleMessage>) -> bool {
    let message = match event.kind {
        EventKind::TangibleAdded | EventKind::TangibleMoved => event.tangible.as_ref().map(|tangible| TangibleMessage::Tracked {
            id: tangible.id,
            pattern: tangible.pattern_name.clone(),
            center: tangible.center,
            rotation_rad: tangible.rotation_rad,
            pins: tangible.pins.to_vec(),
        }),
        EventKind::TangibleRemoved => event.tangible.as_ref().map(|tangible| TangibleMessage::Lifted { id: tangible.id }),
        _ => None,
    };
    match message {
        Some(message) => sender.send(message).await.is_ok(),
        None => true,
    }
}

/// The calibrated surface extent from the daemon's device info -
/// `None` when the daemon reports no complete calibration.
fn surface_size(info: &DeviceInfo) -> Option<Vec2<Millimeters>> {
    let calibration = Calibration::with_bounds(info.x_res?, info.y_res?, info.x_min?, info.x_max?, info.y_min?, info.y_max?);
    let size = Vec2::from_mm(calibration.width_mm(), calibration.height_mm());
    (size.x > 0.0 && size.y > 0.0).then_some(size)
}
