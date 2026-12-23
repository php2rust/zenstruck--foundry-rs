//! Port of `FactoryClassAlreadyExistException`.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/Exception/FactoryClassAlreadyExistException.php

use php_value::Thrown;

/// `FactoryClassAlreadyExistException::class`.
pub const FACTORY_CLASS_ALREADY_EXIST: &str =
    "Zenstruck\\Foundry\\Maker\\Factory\\Exception\\FactoryClassAlreadyExistException";

/// `new FactoryClassAlreadyExistException($factoryClass)`.
#[must_use]
pub fn factory_class_already_exist(factory_class: &str) -> Thrown {
    Thrown::new(
        FACTORY_CLASS_ALREADY_EXIST,
        format!("Factory \"{factory_class}\" already exists."),
        0,
    )
}
