//! [`TangibleMessage`] - the flattened daemon stream the GUI
//! consumes.

use smearor_commons_geometry::Millimeters;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use tangible_objects_model::PatternName;
use tangible_objects_model::TangibleId;

/// One update from the tangible-objects daemon.
///
/// Positions arrive in surface millimeters (the touch device's
/// calibrated frame); the consumer maps them onto its pixels with a
/// [`SurfaceFit`](tangible_objects_model::SurfaceFit) built from
/// `Surface`'s size.
#[derive(Debug, Clone)]
pub enum TangibleMessage {
    /// The daemon reported its calibrated surface size - the base of
    /// the millimeter-to-pixel mapping. Sent once per connection,
    /// before the first `Tracked`.
    Surface {
        /// The usable touch surface extent in millimeters.
        size: Vec2<Millimeters>,
    },
    /// A tangible's pose changed (`TANGIBLE_ADDED` / `TANGIBLE_MOVED`).
    Tracked {
        /// The daemon's tracking ID.
        id: TangibleId,
        /// The matched pattern's profile name.
        pattern: PatternName,
        /// Smoothed centroid in surface millimeters.
        center: Vec2<Millimeters>,
        /// Smoothed orientation in radians.
        rotation_rad: RotationRad,
        /// Live positions of the object's contact pins in surface
        /// millimeters.
        pins: Vec<Vec2<Millimeters>>,
    },
    /// A tangible was lifted or its tracking expired.
    Lifted {
        /// The daemon's tracking ID.
        id: TangibleId,
    },
    /// The daemon could not be reached or the connection dropped -
    /// the task retries; the consumer may fall back to touch input.
    Offline,
}
