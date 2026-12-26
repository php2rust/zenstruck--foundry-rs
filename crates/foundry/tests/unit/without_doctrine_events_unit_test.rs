//! Upstream: zenstruck/foundry tests/Unit/WithoutDoctrineEventsUnitTest.php

use php2rs_compatibility_tools::value::php_array;

use crate::fixture::doctrine_events::EntityForDoctrineEventsFactory;
use crate::fixture::{attributes, factories, new, prop, s};

/// `Zenstruck\Foundry\Tests\Fixture\DoctrineEvents\DoctrineEventsSubscriber`.
const DOCTRINE_EVENTS_SUBSCRIBER: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\DoctrineEvents\\DoctrineEventsSubscriber";

#[test]
fn it_has_no_effect_in_unit_test_with_all_doctrine_events() {
    let _foundry = factories();

    let entity = new::<EntityForDoctrineEventsFactory>()
        .without_doctrine_events(&[])
        .create_object(attributes(php_array!["name" => "test"]))
        .unwrap();

    assert_eq!(s("test"), prop(&entity, "name"));
}

#[test]
fn it_has_no_effect_in_unit_test_with_specific_doctrine_event_listener() {
    let _foundry = factories();

    let entity = new::<EntityForDoctrineEventsFactory>()
        .without_doctrine_events(&[DOCTRINE_EVENTS_SUBSCRIBER])
        .create_object(attributes(php_array!["name" => "test"]))
        .unwrap();

    assert_eq!(s("test"), prop(&entity, "name"));
}
