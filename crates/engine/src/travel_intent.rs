//! [`TravelIntent`] - the categorical reading of a steer command.

use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// The categorical travel intent a steer leaves behind: orbit the
/// ring one way, or move in/out. Being categorical, pacman keeps
/// following his ring until the next steer - a stale world-space
/// vector can no longer drift him off the ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TravelIntent {
    /// Orbit the rings clockwise (screen coordinates, y down).
    OrbitCw,
    /// Orbit the rings counter-clockwise.
    OrbitCcw,
    /// Move toward the ghost house.
    Inward,
    /// Move toward the outer rim.
    Outward,
}

impl TravelIntent {
    /// The intent matching `direction` seen from `position` on a
    /// board centered at `center` - the dominant axis wins: mostly
    /// tangential means orbit, mostly radial means in or out.
    pub fn of(direction: Vec2<Pixels>, position: Vec2<Pixels>, center: Vec2<Pixels>) -> Self {
        let out = (position - center).normalized();
        let tangential = direction.x * -out.y + direction.y * out.x;
        let radial = direction.x * out.x + direction.y * out.y;
        if tangential.abs() >= radial.abs() {
            if tangential >= 0.0 { Self::OrbitCw } else { Self::OrbitCcw }
        } else if radial >= 0.0 {
            Self::Outward
        } else {
            Self::Inward
        }
    }

    /// The world-space direction this intent points at `position` -
    /// orbit intents re-derive the ring tangent on every junction,
    /// so they never stale.
    pub fn direction_at(&self, position: Vec2<Pixels>, center: Vec2<Pixels>) -> Vec2<Pixels> {
        let out = (position - center).normalized();
        match self {
            Self::OrbitCw => Vec2::new(-out.y, out.x),
            Self::OrbitCcw => Vec2::new(out.y, -out.x),
            Self::Inward => -out,
            Self::Outward => out,
        }
    }
}
