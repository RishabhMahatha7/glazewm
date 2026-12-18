
use std::time::{Duration, Instant};

use super::Easing;

/// Controls the horizontal slide between two workspaces.
#[derive(Debug, Clone)]
pub struct WorkspaceTransition {
    started_at: Instant,
    duration: Duration,
    width: i32,
    direction: i32,
    easing: Easing,
}

impl WorkspaceTransition {
    pub fn new(width: i32, direction: i32) -> Self {
        Self {
            started_at: Instant::now(),
            duration: Duration::from_millis(350),
            width: width.max(1),
            direction: if direction < 0 { -1 } else { 1 },
            easing: Easing::EaseInOutCubic,
        }
    }

    /// Returns (outgoing offset, incoming offset).
    pub fn sample(&self, now: Instant) -> (i32, i32) {
        let elapsed = now.saturating_duration_since(self.started_at);

        let progress = if self.duration.is_zero() {
            1.0
        } else {
            (elapsed.as_secs_f32() / self.duration.as_secs_f32())
                .clamp(0.0, 1.0)
        };

        let eased = self.easing.sample(progress);
        let distance = self.width as f32;

        let outgoing =
            (self.direction as f32 * distance * eased).round() as i32;

        let incoming =
            (-self.direction as f32 * distance * (1.0 - eased)).round()
                as i32;

        (outgoing, incoming)
    }

    pub fn is_finished(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.started_at) >= self.duration
    }
}
