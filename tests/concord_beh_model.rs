use maelstrom_concord::concord::abl::Expression;
use maelstrom_concord::concord::bdd::Index;
use maelstrom_concord::concord::beh::{
    self, BehBus, BehDerivative, BehDriver, BehFigure, BehGeneric, BehGex, BehInput, BehLibrary,
    BehList, BehMessage, BehNodeDriver, BehPort, BehQuad, BehRegister, BehSignal,
};
use std::sync::Arc;

fn names(list: &BehList<BehPort>) -> Vec<&str> {
    list.iter().map(|port| port.name.as_ref()).collect()
}

fn port_list(names: &[&str]) -> BehList<BehPort> {
    names
        .iter()
        .map(|name| BehPort::new(name, 'I', 'B'))
        .collect()
}

fn derivative_list(indexes: &[i16]) -> BehList<BehDerivative> {
    indexes
        .iter()
        .map(|index| BehDerivative::new(None, *index))
        .collect()
}

#[test]
fn constants_match_the_upstream_headers() {
    assert_eq!(
        beh::UPSTREAM_HEADERS,
        ["beh.h", "cst.h"],
        "installed headers"
    );
    assert_eq!(beh::VERSION, "v111", "beh_getvers value");
    assert_eq!(beh::GENERIC, 203_698, "BEH_GENERIC");
    assert_eq!(beh::STABLE, 0x01, "BEH_STABLE");
    assert_eq!(
        [
            beh::NODE_BDD,
            beh::NODE_GEX,
            beh::NODE_VARLIST,
            beh::NODE_DERIVATE,
            beh::NODE_USER,
            beh::NODE_QUAD
        ],
        [1, 2, 4, 8, 0x10, 0x20],
        "BEH_NODE_* values"
    );
    assert_eq!(
        [
            beh::CHECK_DRIVERS,
            beh::CHECK_EMPTY,
            beh::ARCHITECTURE_VHDL,
            beh::ARCHITECTURE_C
        ],
        [1, 2, 1, 2],
        "BEH_CHK_* and BEH_ARC_* values"
    );
    assert_eq!(
        [
            beh::FIGURE_DEPEND,
            beh::FIGURE_ZERODELAY,
            beh::FIGURE_TIMEUNIT_MASK
        ],
        [4, 8, 7],
        "BEH_FIG_* values"
    );
    assert_eq!(
        [
            beh::CONDITION_UNKNOWN,
            beh::CONDITION_PRECEDE,
            beh::CONDITION_NOPRECEDE,
            beh::ASSIGN_INERTIAL,
            beh::ASSIGN_TRANSPORT
        ],
        [0, 1, 2, 0x10, 0x20],
        "BEH_CND_* and BEH_ASG_* values"
    );
    assert_eq!(
        [
            beh::TIME_FS,
            beh::TIME_PS,
            beh::TIME_NS,
            beh::TIME_US,
            beh::TIME_MS
        ],
        [1, 2, 3, 4, 5],
        "BEH_TU__* values"
    );
}

#[test]
fn add_inserts_at_the_head() {
    let mut list = port_list(&["b"]);
    list.add(BehPort::new("a", 'O', 'B'));
    assert_eq!(
        names(&list),
        ["a", "b"],
        "beh_add* puts the new record first"
    );
}

#[test]
fn default_list_is_empty() {
    let list: BehList<BehPort> = BehList::default();
    assert!(list.is_empty(), "a default list has no record");
    assert_eq!(list.len(), 0, "a default list has length zero");
}

#[test]
fn get_and_slice_expose_the_head_first_order() {
    let list = port_list(&["a", "b"]);
    assert_eq!(
        list.get(1).map(|port| port.name.as_ref()),
        Some("b"),
        "second record"
    );
    assert_eq!(list.get(2), None, "past the tail");
    assert_eq!(list.as_slice().len(), 2, "slice length");
    assert_eq!((&list).into_iter().count(), 2, "reference iteration");
}

#[test]
fn iter_mut_edits_records_in_place() {
    let mut list = port_list(&["a", "b"]);
    for port in list.iter_mut() {
        port.direction = 'Z';
    }
    assert!(
        list.iter().all(|port| port.direction == 'Z'),
        "every direction edited"
    );
}

#[test]
fn append_puts_the_tail_after_the_head_list() {
    let mut list = port_list(&["a", "b"]);
    list.append(port_list(&["c"]));
    assert_eq!(
        names(&list),
        ["a", "b", "c"],
        "beh_apd* appends the second list"
    );
}

#[test]
fn delete_returns_the_record_at_the_position() {
    let mut list = port_list(&["a", "b", "c"]);
    let removed = list.delete(1).expect("position 1 exists");
    assert_eq!(removed.name.as_ref(), "b", "removed record");
    assert_eq!(names(&list), ["a", "c"], "remaining records");
}

#[test]
fn delete_out_of_range_leaves_the_list_unchanged() {
    let mut list = port_list(&["a"]);
    assert_eq!(list.delete(1), None, "no record at position 1");
    assert_eq!(list.len(), 1, "list unchanged");
}

#[test]
fn clear_drops_every_record() {
    let mut list = port_list(&["a", "b"]);
    list.clear();
    assert!(list.is_empty(), "beh_fre* empties the list");
}

#[test]
fn find_returns_the_first_record_with_the_name() {
    let mut list = port_list(&["a", "b"]);
    list.add(BehPort::new("b", 'O', 'X'));
    let found = list.find("b").expect("b is present");
    assert_eq!(found.direction, 'O', "the head-most b wins");
    assert_eq!(list.find("zz"), None, "absent name");
}

#[test]
fn find_mut_edits_the_first_record_with_the_name() {
    let mut list = port_list(&["a", "b"]);
    list.find_mut("b").expect("b is present").kind = 'M';
    assert_eq!(
        list.find("b").map(|port| port.kind),
        Some('M'),
        "edited kind"
    );
    assert!(list.find_mut("zz").is_none(), "absent name");
}

#[test]
fn remove_by_name_removes_only_the_first_match() {
    let mut list = port_list(&["a", "b"]);
    list.add(BehPort::new("b", 'O', 'X'));
    let removed = list.remove_by_name("b").expect("b is present");
    assert_eq!(removed.direction, 'O', "the first b is removed");
    assert_eq!(names(&list), ["a", "b"], "the second b stays");
}

#[test]
fn remove_by_name_without_match_leaves_the_list_unchanged() {
    let mut list = port_list(&["a"]);
    assert_eq!(list.remove_by_name("zz"), None, "absent name");
    assert_eq!(list.len(), 1, "list unchanged");
}

#[test]
fn messages_are_found_by_label() {
    let mut list = BehList::new();
    list.add(BehMessage::new("Chk", 'E', "Boom", None, None));
    assert_eq!(
        list.find("chk").map(|message| message.level),
        Some('E'),
        "label lookup"
    );
}

#[test]
fn message_keeps_text_but_interns_label() {
    let message = BehMessage::new(
        "Chk",
        'W',
        "Mixed Case",
        Some(Expression::one()),
        Some(Index::ONE),
    );
    assert_eq!(
        (message.label.as_ref(), message.message.as_str()),
        ("chk", "Mixed Case"),
        "label lowercased, text untouched"
    );
    assert_eq!(
        message.expression,
        Some(Expression::one()),
        "expression kept"
    );
    assert_eq!(message.node, Some(Index::ONE), "node kept");
}

#[test]
fn port_interns_its_name() {
    let port = BehPort::new("DataIn", 'I', 'B');
    assert_eq!(
        (port.name.as_ref(), port.direction, port.kind),
        ("datain", 'I', 'B'),
        "name interned, characters kept"
    );
}

#[test]
fn namealloc_shares_one_allocation_across_beh_record_kinds() {
    let input = BehInput::new("VDD");
    let signal = BehSignal::new("vdd", None, None);
    let port = BehPort::new("VdD", 'I', 'B');
    let bus = BehBus::new("vdd", BehList::new(), BehList::new(), 'W');
    let register = BehRegister::new("VDD", BehList::new(), BehList::new());
    let message = BehMessage::new("vdd", 'E', "text", None, None);
    let figure = BehFigure::new("VdD");
    let generic = BehGeneric::new("VDD", "vdd", None);
    let names = [
        &input.name,
        &signal.name,
        &port.name,
        &bus.name,
        &register.name,
        &message.label,
        &figure.name,
        &generic.name,
        &generic.type_name,
    ];

    assert!(
        names[1..].iter().all(|name| Arc::ptr_eq(names[0], name)),
        "case-normalized names across record kinds share one process allocation"
    );
}

#[test]
fn driver_defaults_to_inertial_zero_delay_and_keeps_label_case() {
    let driver = BehDriver::new(
        Some("Lbl"),
        Some(Expression::one()),
        Some(Expression::zero()),
    );
    assert_eq!(driver.label.as_deref(), Some("Lbl"), "label not interned");
    assert_eq!(
        (driver.time, driver.flag),
        (0, beh::ASSIGN_INERTIAL),
        "defaults"
    );
    assert_eq!(driver.condition, Some(Expression::one()), "condition kept");
    assert_eq!(driver.value, Some(Expression::zero()), "value kept");
}

#[test]
fn driver_label_may_be_absent() {
    let driver = BehDriver::new(None, None, None);
    assert_eq!(driver.label, None, "no label");
}

#[test]
fn node_driver_defaults_to_inertial_zero_delay() {
    let driver = BehNodeDriver::new(Some(Index::ZERO), Some(Index::ONE));
    assert_eq!(
        (driver.condition, driver.value, driver.time, driver.flag),
        (Some(Index::ZERO), Some(Index::ONE), 0, beh::ASSIGN_INERTIAL),
        "node driver defaults"
    );
}

#[test]
fn signal_interns_name_and_defaults_to_inertial() {
    let signal = BehSignal::new("Out1", Some(Expression::atom("a")), Some(Index::MIN));
    assert_eq!(signal.name.as_ref(), "out1", "name interned");
    assert_eq!(
        (signal.time, signal.flag),
        (0, beh::ASSIGN_INERTIAL),
        "defaults"
    );
    assert_eq!(
        signal.expression,
        Some(Expression::atom("a")),
        "expression kept"
    );
    assert_eq!(signal.node, Some(Index::MIN), "node kept");
}

#[test]
fn bus_interns_name_and_keeps_drivers() {
    let drivers: BehList<BehDriver> = [BehDriver::new(None, None, None)].into_iter().collect();
    let nodes: BehList<BehNodeDriver> = [BehNodeDriver::new(None, None)].into_iter().collect();
    let bus = BehBus::new("Bus0", drivers, nodes, 'M');
    assert_eq!(bus.name.as_ref(), "bus0", "name interned");
    assert_eq!(
        (bus.drivers.len(), bus.node_drivers.len(), bus.kind),
        (1, 1, 'M'),
        "contents"
    );
}

#[test]
fn buses_are_found_by_name() {
    let mut buses = BehList::new();
    buses.add(BehBus::new("Bus0", BehList::new(), BehList::new(), 'W'));
    assert!(buses.find("bus0").is_some(), "bus lookup by interned name");
}

#[test]
fn register_interns_name_and_keeps_drivers() {
    let drivers: BehList<BehDriver> = [BehDriver::new(None, None, None)].into_iter().collect();
    let register = BehRegister::new("Reg0", drivers, BehList::new());
    assert_eq!(register.name.as_ref(), "reg0", "name interned");
    assert_eq!(register.drivers.len(), 1, "drivers kept");
    assert!(register.node_drivers.is_empty(), "no node driver");
}

#[test]
fn registers_are_found_by_name() {
    let mut registers = BehList::new();
    registers.add(BehRegister::new("Reg0", BehList::new(), BehList::new()));
    assert!(registers.find("reg0").is_some(), "register lookup");
}

#[test]
fn input_starts_without_references() {
    let input = BehInput::new("In0");
    assert_eq!(input.name.as_ref(), "in0", "name interned");
    assert!(
        [
            &input.output_refs,
            &input.bus_refs,
            &input.aux_refs,
            &input.register_refs,
            &input.bux_refs,
            &input.message_refs,
            &input.delayed_refs
        ]
        .iter()
        .all(|references| references.is_empty()),
        "beh_addberin leaves every reference chain NULL"
    );
}

#[test]
fn inputs_are_found_by_name() {
    let mut inputs = BehList::new();
    inputs.add(BehInput::new("In0"));
    assert!(inputs.find("in0").is_some(), "input lookup");
}

#[test]
fn generic_interns_name_and_type() {
    let generic = BehGeneric::new("Width", "Integer", Some(vec![8]));
    assert_eq!(
        (
            generic.name.as_ref(),
            generic.type_name.as_ref(),
            generic.value.as_deref()
        ),
        ("width", "integer", Some([8].as_slice())),
        "generic fields"
    );
}

#[test]
fn generic_value_returns_the_bytes_of_the_named_generic() {
    let mut figure = BehFigure::new("F");
    figure
        .generics
        .add(BehGeneric::new("Width", "integer", Some(vec![8, 9])));
    assert_eq!(
        figure.generic_value("width"),
        Some([8, 9].as_slice()),
        "stored bytes"
    );
}

#[test]
fn generic_value_is_none_for_a_missing_generic() {
    let figure = BehFigure::new("F");
    assert_eq!(figure.generic_value("width"), None, "absent generic");
}

#[test]
fn generic_value_is_none_for_a_generic_without_value() {
    let mut figure = BehFigure::new("F");
    figure
        .generics
        .add(BehGeneric::new("width", "integer", None));
    assert_eq!(figure.generic_value("width"), None, "NULL value");
}

#[test]
fn gex_keeps_operands_term_and_kind() {
    let gex = BehGex::new(vec![BehGex::new(Vec::new(), 7, 1)], 0, 2);
    assert_eq!(gex.operands.len(), 1, "operand kept");
    assert_eq!((gex.term, gex.kind), (0, 2), "term and kind");
}

#[test]
fn derivative_lists_remove_by_index() {
    let mut list = derivative_list(&[3, 5, 3]);
    let removed = list.remove_index(3).expect("index 3 exists");
    assert_eq!(removed.index, 3, "removed derivative");
    assert_eq!(list.len(), 2, "only the first match goes");
}

#[test]
fn derivative_removal_matches_a_real_zero_index() {
    let mut list = derivative_list(&[0, 1]);
    assert!(
        list.remove_index(0).is_some(),
        "index zero is a normal key here"
    );
}

#[test]
fn derivative_removal_without_match_leaves_the_list_unchanged() {
    let mut list = derivative_list(&[1]);
    assert_eq!(list.remove_index(9), None, "absent index");
    assert_eq!(list.len(), 1, "list unchanged");
}

#[test]
fn derivative_keeps_its_node() {
    let derivative = BehDerivative::new(Some(Index::MIN), -2);
    assert_eq!(
        (derivative.node, derivative.index),
        (Some(Index::MIN), -2),
        "fields"
    );
}

#[test]
fn quad_is_created_without_user_data() {
    let quad = BehQuad::new(
        Some(Index::ONE),
        Some(BehGex::new(Vec::new(), 1, 1)),
        vec!["x".to_owned()],
        derivative_list(&[1]),
    );
    assert_eq!(quad.user, None, "USER starts NULL");
    assert_eq!(quad.bdd, Some(Index::ONE), "bdd kept");
    assert_eq!(quad.gex.as_ref().map(|gex| gex.term), Some(1), "gex kept");
    assert_eq!(quad.variables, ["x"], "variable list kept");
    assert_eq!(quad.derivatives.len(), 1, "derivatives kept");
}

#[test]
fn new_figure_is_empty_with_default_time() {
    let figure = BehFigure::new("Top");
    assert_eq!(figure.name.as_ref(), "top", "name interned");
    assert_eq!(
        (figure.time_unit, figure.time_step),
        (beh::TIME_PS, 1),
        "default time settings"
    );
    assert_eq!(
        (figure.error_flag, figure.description_type, figure.flags),
        (false, 0, 0),
        "flags cleared"
    );
    assert!(
        figure.registers.is_empty()
            && figure.messages.is_empty()
            && figure.inputs.is_empty()
            && figure.outputs.is_empty()
            && figure.buses.is_empty()
            && figure.auxiliaries.is_empty()
            && figure.delayed.is_empty()
            && figure.bux.is_empty()
            && figure.ports.is_empty()
            && figure.generics.is_empty(),
        "every list starts empty"
    );
}

#[test]
fn library_adds_figures_at_the_head_with_its_time_settings() {
    let mut library = BehLibrary::new();
    library.add_figure("First");
    library.time_unit = beh::TIME_NS;
    library.time_step = 10;
    library.add_figure("Second");
    let head = library.figures.get(0).expect("a figure was added");
    assert_eq!(head.name.as_ref(), "second", "newest figure first");
    assert_eq!(
        (head.time_unit, head.time_step),
        (beh::TIME_NS, 10),
        "library time"
    );
    let tail = library.figures.get(1).expect("two figures were added");
    assert_eq!(
        (tail.time_unit, tail.time_step),
        (beh::TIME_PS, 1),
        "older figure unchanged"
    );
}

#[test]
fn library_figures_are_removed_by_name() {
    let mut library = BehLibrary::default();
    library.add_figure("Top");
    let removed = library.figures.remove_by_name("top");
    assert_eq!(
        removed.map(|figure| figure.name.to_string()),
        Some("top".to_owned()),
        "beh_rmvbefig"
    );
}

#[test]
fn signals_are_found_by_name() {
    let mut outputs = BehList::new();
    outputs.add(BehSignal::new("Out1", None, None));
    assert!(
        outputs.find("out1").is_some(),
        "output lookup by interned name"
    );
}
