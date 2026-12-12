//! [`DemoStage`] - the intermission demo's little script.

/// The intermission's sub-state - the attract demo's little script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoStage {
    /// The remaining dots vanish one by one - a random pick every
    /// `demo_sweep` tick.
    Sweep,
    /// The board is bare, pacman parked - the next pill appears
    /// when `demo_left` runs out.
    Wait,
    /// A pill sits on its node - autopilot pacman races to it.
    Hunt,
}
