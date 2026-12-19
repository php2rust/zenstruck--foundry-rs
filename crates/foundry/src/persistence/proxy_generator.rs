//! Port of `ProxyGenerator`: the object a factory makes in a data
//! provider, a native lazy ghost that the factory creates when the test
//! first uses it.
//!
//! Not ported: proxy classes (`wrap()` and `PersistentProxyObjectFactory`):
//! Symfony 8 has no `LazyProxyTrait`.
//!
//! Upstream: zenstruck/foundry src/Persistence/ProxyGenerator.php

use php_value::{Object, Thrown, Value};

use crate::configuration::Configuration;
use crate::exception::logic;
use crate::factory::{Attributes, Factory};
use crate::object::doctrine_object::{initialize_lazy_object, new_lazy_ghost};
use crate::object::hydrator::hydrate_from_other_object;
use crate::object::instantiator::InstantiatorCallable;

/// `ProxyGenerator::wrapFactory($factory)`.
///
/// # Errors
///
/// A `ReflectionException` when the factory's class is not declared.
pub fn wrap_factory(factory: &Factory) -> Result<Object, Thrown> {
    let factory = factory.clone();
    let class = factory.class().to_owned();
    new_lazy_ghost(&class, move |ghost| {
        if Configuration::instance()?.in_a_data_provider() && factory.is_persisting()? {
            return Err(logic(
                "Cannot access to a persisted object inside a data provider.",
            ));
        }

        let instantiator = factory.instantiator()?;
        let ghost = ghost.clone();

        factory
            // small hack to instantiate into the ghost object
            .instantiate_with(InstantiatorCallable::callable(move |parameters, class| {
                let object = instantiator.invoke(parameters, class)?;
                hydrate_from_other_object(&ghost, &object)?;

                Ok(ghost.clone())
            }))
            .create(Attributes::default())?;
        Ok(())
    })
}

/// `ProxyGenerator::unwrap($what)`: initializes the lazy objects that the
/// value is, or that an array holds.
///
/// # Errors
///
/// What an initializer throws.
pub fn unwrap(what: &Value) -> Result<(), Thrown> {
    match what {
        Value::Array(array) => array.values().try_for_each(unwrap),
        Value::Object(object) => initialize_lazy_object(object),
        _ => Ok(()),
    }
}
