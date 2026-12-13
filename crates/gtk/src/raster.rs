//! The static-layer raster worker - repaints the maze off the GTK
//! main loop whenever its cache key changes.
//!
//! [`Scene`](crate::scene::Scene)'s tick submits a [`StaticJob`]
//! (the maze, its arena layout and the paint parameters) over a
//! bounded channel whenever the [`StaticKey`] changes - resize,
//! level switch, config pick. The worker paints the backdrop, the
//! corridor guides, the wall strokes and the markers into an
//! [`ImageSurface`] and ships the `Send` token back on an async
//! channel; a `spawn_local` consumer uploads it to the
//! [`CachedScene`]. Jobs queue at most one deep - a busy worker
//! drops stale layouts.
//!
//! [`CachedScene`]: smearor_commons_drawing::CachedScene

use crate::maze_paint;
use crate::static_key::StaticKey;
use cairo::Context;
use cairo::Format;
use cairo::ImageSurface;
use cairo::ImageSurfaceDataOwned;
use parcman_model::Arena;
use parcman_model::Maze;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::SyncSender;
use std::sync::mpsc::sync_channel;
use std::thread;
use tracing::error;
use tracing::warn;

/// One static-layer repaint request - everything the worker needs
/// to paint the maze in surface pixels.
pub struct StaticJob {
    /// The cache key the job was submitted under.
    pub key: StaticKey,
    /// The maze topology to paint.
    pub maze: Arc<Maze>,
    /// The board's pixel layout on `key.extent`.
    pub arena: Arena,
}

/// Starts the raster thread: returns the job queue (capacity 1 -
/// a busy worker drops newer submissions) and the finished-surface
/// channel the GTK side consumes.
pub fn spawn() -> (SyncSender<StaticJob>, async_channel::Receiver<ImageSurfaceDataOwned>) {
    let (job_tx, job_rx) = sync_channel::<StaticJob>(1);
    let (frame_tx, frame_rx) = async_channel::bounded(1);
    if let Err(error) = thread::Builder::new().name("parcman-raster".to_string()).spawn(move || run(job_rx, frame_tx)) {
        error!(%error, "raster thread failed to spawn");
    }
    (job_tx, frame_rx)
}

/// The worker loop - one job in flight; a newer job replaces a
/// queued older one by emptying the channel first.
fn run(rx: Receiver<StaticJob>, tx: async_channel::Sender<ImageSurfaceDataOwned>) {
    while let Ok(mut job) = rx.recv() {
        // Take the freshest queued job - a resize burst only paints
        // the final size.
        while let Ok(newer) = rx.try_recv() {
            job = newer;
        }
        let surface = ImageSurface::create(Format::ARgb32, job.key.extent.x as i32, job.key.extent.y as i32)
            .ok()
            .and_then(|surface| {
                let ctx = Context::new(&surface).ok()?;
                maze_paint::paint(&ctx, &job.maze, &job.arena, job.key.wall_fraction, job.key.opacity);
                drop(ctx);
                surface.take_data().ok()
            });
        match surface {
            Some(data) => {
                if tx.try_send(data).is_err() {
                    // The GUI is gone or a fresher frame is queued -
                    // drop the work.
                }
            }
            None => warn!("static raster failed - surface creation returned an error"),
        }
    }
}
