//! Upstream: zenstruck/foundry tests/Integration/Persistence/FactoryWithHooksInInitializeTest.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by its factories (Arc)"
)]

use std::sync::Arc;

use php2rs_zenstruck_foundry::factory::{Attributes, Factory};

use super::generic_factory_test_case::ok;
use crate::fixture::factories::WithHooksInInitializeFactory;
use crate::fixture::{call, text};
use crate::kernel::foundry_test::{KernelTest, Traits};

#[test]
fn it_can_access_current_factory_in_hooks() {
    let _test = KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\Persistence\\FactoryWithHooksInInitializeTest",
        Traits::Factories,
    );

    let address = ok(ok(Factory::new(
        Arc::new(WithHooksInInitializeFactory),
        Attributes::default(),
    ))
    .without_persisting()
    .create_object(Attributes::default()));

    assert_eq!(
        "beforeInstantiate - afterInstantiate",
        text(&call(&address, "getCity", &[]))
    );
}
