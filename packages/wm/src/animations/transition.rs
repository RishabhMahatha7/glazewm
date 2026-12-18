use std::time::{Duration, Instant};

use wm_platform::Rect;

use crate::animations::easing::Easing;

#[derive(Debug, Clone)]
pub struct Transition {
    pub from: Rect,
    pub to: Rect,
    pub started_at: Instant,
    pub duration: Duration,
    pub easing: Easing,
}

impl Transition {
    pub fn new(
        from: Rect,
        to: Rect,
        duration: Duration,
        easing: Easing,
    ) -> Self {
        Self {
            from,
            to,
            started_at: Instant::now(),
            duration,
            easing,
        }
    }

    pub fn sample(&self, now: Instant) -> Rect {
        if self.duration.is_zero() {
            return self.to.clone();
        }

        let elapsed = now.saturating_duration_since(self.started_at);

        let progress =
            elapsed.as_secs_f32() / self.duration.as_secs_f32();

        let t = self.easing.sample(progress);

        Rect::from_ltrb(
            interpolate(self.from.left, self.to.left, t),
            interpolate(self.from.top, self.to.top, t),
            interpolate(self.from.right, self.to.right, t),
            interpolate(self.from.bottom, self.to.bottom, t),
        )
    }

    pub fn is_finished(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.started_at) >= self.duration
    }
}

fn interpolate(from: i32, to: i32, t: f32) -> i32 {
    (from as f32 + (to - from) as f32 * t).round() as i32
}
