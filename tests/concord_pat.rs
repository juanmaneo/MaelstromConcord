use maelstrom_concord::concord::pat::{EventList, PatternEvent};

#[test]
fn event_list_prepends_events_and_initializes_simulated_value_from_user_value() {
    let mut events = EventList::new();
    assert!(events.is_empty());

    let inserted = events.add(3, b'0');
    assert_eq!(
        *inserted,
        PatternEvent {
            index: 3,
            user_value: b'0',
            simulated_value: b'0',
        }
    );

    events.add(9, b'*');
    assert_eq!(
        events.iter().copied().collect::<Vec<_>>(),
        vec![
            PatternEvent {
                index: 9,
                user_value: b'*',
                simulated_value: b'*',
            },
            PatternEvent {
                index: 3,
                user_value: b'0',
                simulated_value: b'0',
            },
        ]
    );
}

#[test]
fn event_list_preserves_duplicate_indices_and_u16_boundaries() {
    let mut events = EventList::new();

    events.add(0, b'L');
    events.add(0, b'H');
    events.add(u16::MAX, b'X');

    assert_eq!(
        events.iter().copied().collect::<Vec<_>>(),
        vec![
            PatternEvent {
                index: u16::MAX,
                user_value: b'X',
                simulated_value: b'X',
            },
            PatternEvent {
                index: 0,
                user_value: b'H',
                simulated_value: b'H',
            },
            PatternEvent {
                index: 0,
                user_value: b'L',
                simulated_value: b'L',
            },
        ]
    );
}

#[test]
fn clearing_event_list_is_idempotent_and_allows_reuse() {
    let mut events = EventList::new();

    events.clear();
    events.add(1, b'1');
    events.clear();
    events.clear();

    assert!(events.is_empty());
    assert_eq!(events.len(), 0);

    events.add(2, b'0');
    assert_eq!(events.len(), 1);
    assert_eq!(events.iter().next().map(|event| event.index), Some(2));
}
