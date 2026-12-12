//! [`SpokeIndex`] - identifies one angular sector of the maze.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The index of an angular sector (a spoke) of the circular maze -
/// wraps around `spokes`, so `SpokeIndex(spokes - 1)` neighbours
/// `SpokeIndex(0)`. Spoke `0` points to the bottom of the board.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SpokeIndex(pub u8);

impl SpokeIndex {
    /// The next spoke clockwise - wraps at `spokes`.
    pub fn next(&self, spokes: u8) -> Self {
        Self((self.0 + 1) % spokes.max(1))
    }

    /// The previous spoke counter-clockwise - wraps at `spokes`.
    pub fn prev(&self, spokes: u8) -> Self {
        Self((self.0 + spokes.max(1) - 1) % spokes.max(1))
    }

    /// The spoke mirrored on the vertical axis - `s -> (spokes - s) mod spokes`.
    pub fn mirrored(&self, spokes: u8) -> Self {
        Self((spokes.max(1) - self.0 % spokes.max(1)) % spokes.max(1))
    }
}

impl Display for SpokeIndex {
    /// The spoke number.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::SpokeIndex;

    #[test]
    fn wrap_around() {
        let last = SpokeIndex(15);
        assert_eq!(last.next(16), SpokeIndex(0));
        assert_eq!(SpokeIndex(0).prev(16), last);
        assert_eq!(SpokeIndex(3).next(16), SpokeIndex(4));
    }

    #[test]
    fn mirror_on_vertical_axis() {
        assert_eq!(SpokeIndex(0).mirrored(16), SpokeIndex(0));
        assert_eq!(SpokeIndex(2).mirrored(16), SpokeIndex(14));
        assert_eq!(SpokeIndex(8).mirrored(16), SpokeIndex(8));
    }
}
