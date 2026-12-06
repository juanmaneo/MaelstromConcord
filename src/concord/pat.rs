use std::collections::VecDeque;

pub const UPSTREAM_HEADERS: &[&str] = &["pat.h", "ppt.h", "phl.h"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternEvent {
    pub index: u16,
    pub user_value: u8,
    pub simulated_value: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventList {
    events: VecDeque<PatternEvent>,
}

impl EventList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, index: u16, user_value: u8) -> &PatternEvent {
        self.events.push_front(PatternEvent {
            index,
            user_value,
            simulated_value: user_value,
        });
        self.events
            .front()
            .expect("an inserted event is at the front of the list")
    }

    pub fn iter(&self) -> impl Iterator<Item = &PatternEvent> {
        self.events.iter()
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn clear(&mut self) {
        self.events = VecDeque::new();
    }
}
