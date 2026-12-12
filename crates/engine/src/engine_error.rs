//! [`EngineError`] - how engine construction can fail.

use miette::Diagnostic;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;
use thiserror::Error;

/// The engine's failures - construction rejects a degenerate
/// configuration rather than simulating garbage.
#[derive(Debug, Error, Diagnostic)]
pub enum EngineError {
    /// The surface area is too small to lay a board out on.
    #[error("surface too small for the board: {0}")]
    /// The offending surface extent - the `area` the caller gave.
    AreaTooSmall(Vec2<Pixels>),
}
