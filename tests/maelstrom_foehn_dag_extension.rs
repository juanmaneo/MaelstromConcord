use maelstrom_concord::maelstrom::foehn::dag_extension::{
    DagEntity, DagEntityKind, DagExtension, InstanceId,
};

#[test]
fn absent_metadata_uses_upstream_defaults_and_setters_do_not_attach_it() {
    let mut entity = DagEntity::new(DagEntityKind::Net);

    assert!(!DagExtension::is_present(&entity));
    assert!(!DagExtension::is_net_owned(&entity));
    assert!(!DagExtension::is_instance_owned(&entity));
    assert_eq!(DagExtension::get_flags(&entity), 0);
    assert_eq!(DagExtension::get_min_depth(&entity), -1);
    assert_eq!(DagExtension::get_max_depth(&entity), -1);
    assert_eq!(DagExtension::get_driver(&entity), None);

    DagExtension::set_flags(&mut entity, DagExtension::IGNORE);
    DagExtension::reset_flags(&mut entity, DagExtension::IGNORE);
    DagExtension::set_min_depth(&mut entity, 4);
    DagExtension::set_max_depth(&mut entity, 8);
    DagExtension::set_driver(&mut entity, InstanceId::new(17));

    assert!(!DagExtension::is_present(&entity));
    assert_eq!(DagExtension::get_flags(&entity), 0);
    assert_eq!(DagExtension::get_min_depth(&entity), -1);
    assert_eq!(DagExtension::get_max_depth(&entity), -1);
    assert_eq!(DagExtension::get_driver(&entity), None);
}

#[test]
fn property_creation_is_idempotent_and_reports_its_owner_kind() {
    let mut net = DagEntity::new(DagEntityKind::Net);
    let mut instance = DagEntity::new(DagEntityKind::Instance);
    let mut other = DagEntity::new(DagEntityKind::Other);

    DagExtension::create(&mut net);
    DagExtension::set_min_depth(&mut net, 3);
    DagExtension::create(&mut net);
    DagExtension::create(&mut instance);
    DagExtension::create(&mut other);

    assert_eq!(net.kind(), DagEntityKind::Net);
    assert!(DagExtension::is_present(&net));
    assert!(DagExtension::is_net_owned(&net));
    assert!(!DagExtension::is_instance_owned(&net));
    assert!(DagExtension::is_present(&instance));
    assert!(!DagExtension::is_net_owned(&instance));
    assert!(DagExtension::is_instance_owned(&instance));
    assert!(DagExtension::is_present(&other));
    assert!(!DagExtension::is_net_owned(&other));
    assert!(!DagExtension::is_instance_owned(&other));
    assert_eq!(DagExtension::get_min_depth(&net), 3);
}

#[test]
fn flags_are_added_and_removed_as_independent_bits() {
    let mut entity = DagEntity::new(DagEntityKind::Net);
    DagExtension::create(&mut entity);

    DagExtension::set_flags(&mut entity, DagExtension::IGNORE | DagExtension::REACHED);
    DagExtension::reset_flags(&mut entity, DagExtension::IGNORE);

    assert_eq!(DagExtension::get_flags(&entity), DagExtension::REACHED);
}

#[test]
fn depth_fields_and_driver_are_stored_independently() {
    let mut entity = DagEntity::new(DagEntityKind::Net);
    DagExtension::create(&mut entity);

    DagExtension::set_min_depth(&mut entity, 5);
    DagExtension::set_max_depth(&mut entity, 12);
    DagExtension::set_driver(&mut entity, InstanceId::new(42));

    assert_eq!(DagExtension::get_min_depth(&entity), 5);
    assert_eq!(DagExtension::get_max_depth(&entity), 12);
    assert_eq!(DagExtension::get_driver(&entity), Some(InstanceId::new(42)));
    assert_eq!(InstanceId::new(42).value(), 42);
}
