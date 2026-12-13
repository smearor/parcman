//! [`Modules`] - the decoded tracker modules, one per track.

use crate::music::MusicTrack;
use tracing::warn;
use xmrs::core::module::Module;

/// The decoded modules, one per [`MusicTrack`] - `None` where the
/// embedded bytes failed to parse.
pub struct Modules([Option<&'static Module>; 3]);

impl Modules {
    /// Decodes every embedded module once - a `Box::leak` gives the
    /// module a `'static` address so any number of
    /// [`ModSource`]s can borrow it without self-reference games.
    ///
    /// [`ModSource`]: crate::music::ModSource
    pub fn decode() -> Self {
        Self(std::array::from_fn(|index| {
            let track = MusicTrack::ALL[index];
            Module::load(track.bytes())
                .map(|module| Box::leak(Box::new(module)) as &'static Module)
                .map_err(|error| warn!(%error, ?track, "music module undecodable - track stays silent"))
                .ok()
        }))
    }

    /// The decoded module for `track` - `None` undecodable.
    pub fn get(&self, track: MusicTrack) -> Option<&'static Module> {
        self.0[track.index()]
    }
}
