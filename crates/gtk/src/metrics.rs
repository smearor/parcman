//! [`PipelineStats`] - rolling latency measurements across the
//! input -> sim -> raster -> draw pipeline.
//!
//! Each stage records durations into a [`Stat`] accumulator; every
//! [`REPORT_EVERY`] of activity one aggregated line logs on the
//! `parcman::pipeline` target, so `RUST_LOG=
//! 'parcman::pipeline=info'` enables just the measurements.
//!
//! Measured stages:
//!
//! | field | what |
//! |---|---|
//! | `input_age` | GDK event timestamp -> handler entry (queue wait) |
//! | `input_apply` | touch handler wall time |
//! | `sim_step` | the tick's `engine.step` duration |
//! | `raster_queue` | static job submitted -> worker picked it up |
//! | `raster` | maze paint duration in the worker |
//! | `delivery` | raster end -> the frame sink applied it |
//! | `end_to_end` | job submitted -> applied (the visible lag) |

use smearor_commons_timing::ReportWindow;
use smearor_commons_timing::Stat;
use std::time::Duration;
use std::time::Instant;
use tracing::debug;

/// How often the aggregated line logs while samples arrive.
const REPORT_EVERY: Duration = Duration::from_secs(5);

/// The pipeline's rolling stats - one [`Stat`] per stage. Lives on
/// the scene; the raster worker reports its own timings inside the
/// `StaticFrame` it ships, so all recording happens on the main
/// context.
pub struct PipelineStats {
    /// GDK event timestamp -> handler entry.
    input_age: Stat,
    /// Touch handler wall time.
    input_apply: Stat,
    /// The tick's `engine.step` duration.
    sim_step: Stat,
    /// Job submit -> worker start.
    raster_queue: Stat,
    /// Maze paint wall time.
    raster: Stat,
    /// Raster end -> sink applied the frame.
    delivery: Stat,
    /// Job submit -> applied.
    end_to_end: Stat,
    /// Frames consumed in the window.
    frames: u32,
    /// The report cadence.
    report: ReportWindow,
}

impl PipelineStats {
    /// An empty pipeline - reporting starts on the first sample.
    pub fn new() -> Self {
        Self {
            input_age: Stat::new(),
            input_apply: Stat::new(),
            sim_step: Stat::new(),
            raster_queue: Stat::new(),
            raster: Stat::new(),
            delivery: Stat::new(),
            end_to_end: Stat::new(),
            frames: 0,
            report: ReportWindow::new(REPORT_EVERY),
        }
    }

    /// Records the input side: `event_age` is the GDK timestamp's
    /// age at handler entry (queue wait), `apply` the handler's wall
    /// time.
    pub fn record_input(&mut self, event_age: Option<Duration>, apply: Duration) {
        if let Some(age) = event_age {
            self.input_age.record(age);
        }
        self.input_apply.record(apply);
        self.maybe_report();
    }

    /// Records one tick `engine.step` duration.
    pub fn record_step(&mut self, duration: Duration) {
        self.sim_step.record(duration);
        self.maybe_report();
    }

    /// Records one consumed frame - `queue`/`raster` come from the
    /// worker's own clocking, the frame carries its submit and
    /// finish instants.
    pub fn record_frame(&mut self, queue: Duration, raster: Duration, submitted_at: Instant, finished_at: Instant) {
        self.raster_queue.record(queue);
        self.raster.record(raster);
        self.delivery.record(finished_at.elapsed());
        self.end_to_end.record(submitted_at.elapsed());
        self.frames += 1;
        self.maybe_report();
    }

    /// Logs the aggregated line once [`REPORT_EVERY`] passed and
    /// anything was measured since the last one.
    fn maybe_report(&mut self) {
        if self.frames == 0 && self.input_apply.samples() == 0 && self.sim_step.samples() == 0 {
            return;
        }
        if !self.report.due() {
            return;
        }
        let stat = |name: &str, s: &mut Stat| {
            s.take()
                .map(|(avg, max)| format!("{name} {avg:.2}/{max:.2}ms"))
                .unwrap_or_else(|| format!("{name} -"))
        };
        debug!(
            target: "parcman::pipeline",
            "{} | {} | {} | {} | {} | {} | {}",
            stat("input_age", &mut self.input_age),
            stat("input_apply", &mut self.input_apply),
            stat("sim_step", &mut self.sim_step),
            stat("raster_queue", &mut self.raster_queue),
            stat("raster", &mut self.raster),
            stat("delivery", &mut self.delivery),
            stat("end_to_end", &mut self.end_to_end),
        );
        self.frames = 0;
    }
}
