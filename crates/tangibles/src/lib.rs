//! `parcman-tangibles` - the game's bridge to the tangible-objects
//! daemon.
//!
//! [`spawn`] starts a background thread with a small Tokio runtime
//! that connects to the daemon's GraphQL endpoint, reports the
//! calibrated surface size once ([`TangibleMessage::Surface`]) and
//! forwards the `tangibleEvents` subscription as plain
//! [`TangibleMessage`]s over an `async-channel`. The GUI polls the
//! receiver on the GTK main context - no Tokio leaks into it. The
//! task reconnects with a delay until the receiver is dropped.

mod message;
mod task;

pub use message::TangibleMessage;
pub use task::spawn;

// Everything the consumer needs for the mm -> px mapping and the
// event payloads, re-exported so `parcman-gtk` needs no direct
// dependency on the tangible-objects crates.
pub use tangible_objects_client::Endpoint;
pub use tangible_objects_model::DisplayRotation;
pub use tangible_objects_model::PatternName;
pub use tangible_objects_model::SurfaceFit;
pub use tangible_objects_model::TangibleId;
