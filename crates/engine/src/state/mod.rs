//! The engine's sub-states - one bookkeeping struct per concern.
//!
//! [`ParcmanEngine`] used to keep a flat field list; each of these
//! bundles one aspect of the run so the owner stays readable.
//!
//! [`ParcmanEngine`]: crate::ParcmanEngine

mod demo;
mod demo_stage;
mod hunt;
mod phase_clock;
mod pickups;
mod run;

pub use demo::DemoState;
pub use demo_stage::DemoStage;
pub use hunt::Hunt;
pub use phase_clock::PhaseClock;
pub use pickups::Pickups;
pub use run::Run;
