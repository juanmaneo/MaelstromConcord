use std::collections::VecDeque;

/// Header files installed by the upstream Alliance `pat` package.
pub const UPSTREAM_HEADERS: &[&str] = &["pat.h", "ppt.h", "phl.h"];

/// An event stored in a PAT event list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternEvent {
    /// Event position in the pattern sequence.
    pub index: u16,
    /// Value supplied by the pattern description.
    pub user_value: u8,
    /// Initial simulated value, copied from [`Self::user_value`].
    pub simulated_value: u8,
}

/// An owned PAT event list; new events are prepended as in `pat_addpaevt`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventList {
    events: VecDeque<PatternEvent>,
}

impl EventList {
    /// Creates an empty event list.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Prepends an event and initializes its simulated value from the user value.
    pub fn add(&mut self, index: u16, user_value: u8) -> PatternEvent {
        let event = PatternEvent {
            index,
            user_value,
            simulated_value: user_value,
        };
        self.events.push_front(event);
        event
    }

    /// Iterates over events from newest to oldest.
    pub fn iter(&self) -> impl Iterator<Item = &PatternEvent> {
        self.events.iter()
    }

    /// Returns the number of events in the list.
    #[must_use]
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Returns whether the list contains no events.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Removes all events while retaining the list's allocation.
    pub fn clear(&mut self) {
        self.events.clear();
    }
}
