//! Port of `ProxyGenerator`: the lazy ghost that a factory gives in a data
//! provider ([`wrap_factory()`]), and the initialization of the lazy
//! objects in a value ([`unwrap()`]).
//!
//! Not ported: the proxies (`wrap()`, `proxyClassNameFor()`), which need
//! `LazyProxyTrait::createLazyProxy()` of symfony/var-exporter before 8.
//!
//! Upstream: zenstruck/foundry src/Persistence/ProxyGenerator.php

use php2rs_compatibility_tools::value::{Object, Thrown, Value};
use php2rs_doctrine_orm::object::EntityObject;

use crate::configuration::Configuration;
use crate::exception::logic;
use crate::factory::{Attributes, Factory};
use crate::object::hydrator;
use crate::object::instantiator::InstantiatorCallable;

/// `ProxyGenerator::wrapFactory($factory)`: an uninitialized lazy ghost of
/// the factory's class, whose first use creates the object.
///
/// # Errors
///
/// PHP's `ReflectionException` for a class that does not exist.
pub fn wrap_factory(factory: Factory) -> Result<Object, Thrown> {
    let class = factory.class().to_owned();
    EntityObject::new_lazy_ghost(&class, move |ghost| {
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
                hydrator::hydrate_from_other_object(&ghost, &object)?;

                Ok(ghost.clone())
            }))
            .create_object(Attributes::default())?;
        Ok(())
    })
    .ok_or_else(|| {
        Thrown::new(
            "ReflectionException",
            format!("Class \"{class}\" does not exist"),
            -1,
        )
    })
}

/// `ProxyGenerator::unwrap($what)`: initializes the lazy objects that
/// `what` is or that its arrays hold. The port has no proxies, so the
/// value stays the same.
///
/// # Errors
///
/// What an initializer throws.
pub fn unwrap(what: &Value) -> Result<(), Thrown> {
    match what {
        Value::Array(array) => array.iter().try_for_each(|(_, value)| unwrap(value)),
        Value::Object(object) => object.initialize_lazy(),
        _ => Ok(()),
    }
}
