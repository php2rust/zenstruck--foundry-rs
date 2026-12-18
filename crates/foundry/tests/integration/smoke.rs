//! Upstream: none

use foundry::factory::Attributes;

use crate::fixture::factories::GenericEntityFactory;
use crate::fixture::{call, create_one, text};
use crate::kernel::foundry_test::{KernelTest, Traits};

#[test]
fn smoke() {
    let _test = KernelTest::new("Smoke", Traits::FactoriesAndResetDatabase);
    let object = create_one::<GenericEntityFactory>(Attributes::default());
    assert_eq!("default1", text(&call(&object, "getProp1", &[])));
    let id = crate::fixture::prop(&object, "id");
    assert!(!id.is_null(), "{id:?}");
}
