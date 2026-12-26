//! Upstream: zenstruck/foundry tests/Integration/EventsTest.php

use php2rs_compatibility_tools::value::php_array;

use crate::fixture::events::FactoryWithEventListeners;
use crate::fixture::{create_one, prop, text};
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `EventsTest` (`use Factories, RequiresORM, ResetDatabase;`).
#[test]
fn it_can_call_hooks() {
    let _test = KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\EventsTest",
        Traits::FactoriesAndResetDatabase,
    );

    let address = create_one::<FactoryWithEventListeners>(php_array!["name" => "events"]);

    assert_eq!(
        "events
BeforeInstantiate
BeforeInstantiate with Foundry attribute
BeforeInstantiate global
AfterInstantiate
AfterInstantiate with Foundry attribute
AfterInstantiate global
AfterPersist
AfterPersist with Foundry attribute
AfterPersist global",
        text(&prop(&address, "name"))
    );
}
