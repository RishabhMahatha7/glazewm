use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use uuid::Uuid;
use wm_platform::Rect;

use crate::animations::{
    easing::Easing,
    transition::Transition,
};

#[derive(Debug, Default)]
pub struct AnimationEngine {
    transitions: HashMap<Uuid, Transition>,
}

impl AnimationEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn animate(
        &mut self,
        id: Uuid,
        from: Rect,
        to: Rect,
        duration: Duration,
        easing: Easing,
    ) {
        self.transitions.insert(
            id,
            Transition::new(from, to, duration, easing),
        );
    }

    pub fn tick(&mut self, now: Instant) -> Vec<(Uuid, Rect)> {
        let mut frames = Vec::with_capacity(self.transitions.len());

        self.transitions.retain(|id, transition| {
            let rect = transition.sample(now);
            let finished = transition.is_finished(now);

            frames.push((*id, rect));

            !finished
        });

        frames
    }

    pub fn cancel(&mut self, id: &Uuid) {
        self.transitions.remove(id);
    }

    pub fn is_animating(&self, id: &Uuid) -> bool {
        self.transitions.contains_key(id)
    }

    pub fn has_active_animations(&self) -> bool {
        !self.transitions.is_empty()
    }

    pub fn clear(&mut self) {
        self.transitions.clear();
    }
}
