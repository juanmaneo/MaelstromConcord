use maelstrom_concord::concord::abv::{KEEP_AUXILIARY, SYNTHESIS, TRACE, VhdlFlags};

#[test]
fn vhdl_option_masks_match_alliance_constants() {
    let flags: [VhdlFlags; 3] = [TRACE, KEEP_AUXILIARY, SYNTHESIS];

    assert_eq!(flags, [0x0000_0001, 0x0000_0002, 0x0000_0004]);
    assert_eq!(
        flags.into_iter().reduce(|combined, flag| combined | flag),
        Some(0x0000_0007)
    );
}
