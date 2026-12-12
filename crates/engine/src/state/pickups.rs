//! [`Pickups`] - the board's edible content.

/// The dots and energizers a run still offers - eaten flags plus
/// the remaining-dot counter.
#[derive(Debug, Clone)]
pub struct Pickups {
    /// Eaten flags indexed by `DotId::index`.
    pub dots_eaten: Vec<bool>,
    /// The dots still on the board.
    pub dots_left: u32,
    /// Eaten flags indexed like the maze's energizer list.
    pub energizers_eaten: Vec<bool>,
}

impl Pickups {
    /// A full board's pickups - everything edible present.
    pub fn new(dots: usize, energizers: usize) -> Self {
        Self {
            dots_eaten: vec![false; dots],
            dots_left: dots as u32,
            energizers_eaten: vec![false; energizers],
        }
    }
}
