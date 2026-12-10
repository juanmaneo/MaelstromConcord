use maelstrom_concord::maelstrom::crlcore::routing_gauge::RoutingGauge;
use maelstrom_concord::maelstrom::crlcore::routing_gauge_registry::{
    RoutingGaugeMap, RoutingGaugeRegistryDiagnostic,
};

fn gauge(name: &str) -> RoutingGauge {
    RoutingGauge::new(name)
}

#[test]
fn successful_adds_register_by_name_and_each_becomes_default() {
    let mut registry = RoutingGaugeMap::new();
    let first = gauge("sxlib");
    let second = gauge("stdcell");

    registry
        .add_routing_gauge(first.clone())
        .expect("the first gauge is added");
    assert_eq!(registry.get_routing_gauge(Some("sxlib")), Some(&first));
    assert_eq!(registry.get_routing_gauge(None), Some(&first));

    registry
        .add_routing_gauge(second.clone())
        .expect("the second gauge is added");
    assert_eq!(registry.get_routing_gauge(Some("sxlib")), Some(&first));
    assert_eq!(registry.get_routing_gauge(None), Some(&second));
    assert_eq!(registry.get_routing_gauge(Some("")), Some(&second));
}

#[test]
fn get_routing_gauge_returns_none_for_misses_and_an_unset_default() {
    let mut registry = RoutingGaugeMap::new();
    assert!(registry.get_routing_gauge(None).is_none());
    assert!(registry.get_routing_gauge(Some("")).is_none());
    assert!(registry.get_routing_gauge(Some("missing")).is_none());

    registry
        .add_routing_gauge(gauge("sxlib"))
        .expect("the gauge is added");
    assert!(registry.get_routing_gauge(Some("missing")).is_none());
}

#[test]
fn duplicate_add_returns_the_incoming_gauge_without_replacing_the_entry_or_default() {
    let mut registry = RoutingGaugeMap::new();
    let existing = gauge("sxlib");
    let current_default = gauge("stdcell");
    let mut duplicate = gauge("sxlib");
    duplicate.set_symbolic(false);

    registry
        .add_routing_gauge(existing.clone())
        .expect("the first gauge is added");
    registry
        .add_routing_gauge(current_default.clone())
        .expect("the second gauge is added and becomes default");
    let rejected = registry
        .add_routing_gauge(duplicate)
        .expect_err("upstream rejects a duplicate name");

    assert!(!rejected.is_symbolic(), "the rejected value is returned");
    assert!(
        registry
            .get_routing_gauge(Some("sxlib"))
            .expect("the original gauge remains registered")
            .is_symbolic(),
        "the existing value is not replaced"
    );
    assert_eq!(
        registry.get_routing_gauge(None),
        Some(&current_default),
        "a rejected add does not change the default"
    );
}

#[test]
fn set_routing_gauge_selects_and_returns_a_valid_name() {
    let mut registry = RoutingGaugeMap::new();
    let first = gauge("sxlib");
    let second = gauge("stdcell");
    registry
        .add_routing_gauge(first.clone())
        .expect("the first gauge is added");
    registry
        .add_routing_gauge(second)
        .expect("the second gauge is added");

    let selection = registry.set_routing_gauge(Some("sxlib"));

    assert_eq!(selection.gauge, Some(&first));
    assert_eq!(selection.diagnostic, None);
    assert_eq!(registry.get_routing_gauge(None), Some(&first));
}

#[test]
fn invalid_selection_preserves_and_returns_the_previous_default_with_diagnostic() {
    let mut registry = RoutingGaugeMap::new();
    let first = gauge("sxlib");
    let second = gauge("stdcell");
    registry
        .add_routing_gauge(first.clone())
        .expect("the first gauge is added");
    registry
        .add_routing_gauge(second)
        .expect("the second gauge is added");
    let selected = registry.set_routing_gauge(Some("sxlib"));
    assert_eq!(selected.gauge, Some(&first));
    assert_eq!(selected.diagnostic, None);

    let selection = registry.set_routing_gauge(Some("missing"));

    assert_eq!(selection.gauge, Some(&first));
    assert_eq!(
        selection.diagnostic,
        Some(RoutingGaugeRegistryDiagnostic::MissingName {
            name: "missing".to_owned(),
        })
    );
    assert_eq!(registry.get_routing_gauge(None), Some(&first));
}

#[test]
fn empty_or_omitted_selection_keeps_the_current_default() {
    let mut registry = RoutingGaugeMap::new();
    let current = gauge("sxlib");
    registry
        .add_routing_gauge(current.clone())
        .expect("the gauge is added");

    let empty = registry.set_routing_gauge(Some(""));
    assert_eq!(empty.gauge, Some(&current));
    assert_eq!(empty.diagnostic, None);

    let omitted = registry.set_routing_gauge(None);
    assert_eq!(omitted.gauge, Some(&current));
    assert_eq!(omitted.diagnostic, None);
}

#[test]
fn selection_without_a_default_returns_empty_name_diagnostic() {
    let mut registry = RoutingGaugeMap::new();

    let selection = registry.set_routing_gauge(None);

    assert_eq!(selection.gauge, None);
    assert_eq!(
        selection.diagnostic,
        Some(RoutingGaugeRegistryDiagnostic::MissingName {
            name: String::new(),
        })
    );
    assert_eq!(registry.get_routing_gauge(None), None);
}

#[test]
fn empty_gauge_names_are_allowed_but_empty_lookups_remain_default_lookups() {
    let mut registry = RoutingGaugeMap::new();
    let empty_name = gauge("");
    assert_eq!(empty_name.get_name(), "", "RoutingGauge::create accepts it");
    registry
        .add_routing_gauge(empty_name.clone())
        .expect("an empty name is accepted while no default exists");
    assert_eq!(registry.get_routing_gauge(None), Some(&empty_name));
    assert_eq!(registry.get_routing_gauge(Some("")), Some(&empty_name));

    let named = gauge("stdcell");
    registry
        .add_routing_gauge(named.clone())
        .expect("a successful later addition becomes default");
    assert_eq!(registry.get_routing_gauge(Some("")), Some(&named));

    let mut named_default_registry = RoutingGaugeMap::new();
    named_default_registry
        .add_routing_gauge(named.clone())
        .expect("the named default is added");
    let rejected_empty = named_default_registry
        .add_routing_gauge(gauge(""))
        .expect_err("upstream duplicate detection treats an empty name as the current default");
    assert_eq!(rejected_empty.get_name(), "");
    assert_eq!(named_default_registry.get_routing_gauge(None), Some(&named));
}
