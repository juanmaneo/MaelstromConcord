use maelstrom_concord::maelstrom::HardwareBox;

#[test]
fn hardware_box_has_an_unambiguous_public_name_and_coexists_with_rust_box() {
    let bounds = HardwareBox::new(1, 2, 3, 4);
    let heap_value: std::boxed::Box<HardwareBox> = std::boxed::Box::new(bounds);

    assert_eq!(heap_value.get_width(), Ok(2));
    assert_eq!(heap_value.get_height(), Ok(2));
}
