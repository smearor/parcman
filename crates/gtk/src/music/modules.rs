//! [`Modules`] - the decoded tracker modules, one per track.

use crate::music::MusicTrack;
use smearor_commons_audio::Module;
use smearor_commons_audio::decode_module;

/// The decoded modules, one per [`MusicTrack`] - `None` where the
/// embedded bytes failed to parse.
pub struct Modules([Option<&'static Module>; 3]);

impl Modules {
    /// Decodes every embedded module once - a `Box::leak` gives the
    /// module a `'static` address so any number of
    /// [`ModSource`]s can borrow it without self-reference games.
    ///
    /// [`ModSource`]: smearor_commons_audio::ModSource
    pub fn decode() -> Self {
        Self(std::array::from_fn(|index| {
            let track = MusicTrack::ALL[index];
            decode_module(track.bytes())
        }))
    }

    /// The decoded module for `track` - `None` undecodable.
    pub fn get(&self, track: MusicTrack) -> Option<&'static Module> {
        self.0[track.index()]
    }
}
