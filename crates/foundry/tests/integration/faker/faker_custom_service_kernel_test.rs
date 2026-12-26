//! PHP's test calls `customMethod()` of the service. A Rust type cannot
//! extend `Generator`, so the test compares the service's instance.
//!
//! Upstream: zenstruck/foundry tests/Integration/Faker/FakerCustomServiceKernelTest.php

#![expect(
    clippy::disallowed_types,
    reason = "the generator is a shared service (Arc)"
)]

use std::sync::Arc;

use php2rs_fakerphp_faker::Generator;
use php2rs_zenstruck_foundry::functions::faker;
use php2rs_zenstruck_foundry::services::ServiceObject;

use crate::fixture::classes::EXTENDED_GENERATOR;
use crate::fixture::object;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, Traits};

#[test]
fn faker_service_can_be_set() {
    let test = KernelTest::in_environment(
        "Zenstruck\\Foundry\\Tests\\Integration\\Faker\\FakerCustomServiceKernelTest",
        Traits::FactoriesAndResetDatabase,
        "faker_custom_service",
    );

    let service = test.get(EXTENDED_GENERATOR);
    assert_eq!(EXTENDED_GENERATOR, object(&service).class());
    let service = ServiceObject::<Generator>::of(&service).expect(EXTENDED_GENERATOR);
    assert!(Arc::ptr_eq(&service, &ok(faker())));
}
