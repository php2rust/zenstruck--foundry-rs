//! Port of Zenstruck\Foundry\InMemory\DependencyInjection\InMemoryCompilerPass:
//! a service locator of the "in memory" repositories, by target class.
//!
//! `$inMemoryRepositoryClass::_class()` is a static call into the
//! application's code: the port reads its return value from the class
//! registry (the method's recorded `returns`).
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/InMemory/DependencyInjection/InMemoryCompilerPass.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use symfony_dependency_injection::compiler::{CompilerPassInterface, ServiceLocatorTagPass};
use symfony_dependency_injection::{ContainerBuilder, Error, ErrorKind, Reference, Result};

/// `final class InMemoryCompilerPass implements CompilerPassInterface`.
#[derive(Debug, Clone, Copy, Default)]
pub struct InMemoryCompilerPass;

impl InMemoryCompilerPass {
    /// `InMemoryCompilerPass::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\InMemory\\DependencyInjection\\InMemoryCompilerPass";
}

impl CompilerPassInterface for InMemoryCompilerPass {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn process(&mut self, container: &mut ContainerBuilder) -> Result<()> {
        // create a service locator with all "in memory" repositories, indexed by target class
        let ids: Vec<String> = container
            .find_tagged_service_ids("foundry.in_memory.repository", false)?
            .keys()
            .map(str::to_owned)
            .collect();
        let registry = container.class_registry();
        let mut services = PhpArray::new();
        for id in &ids {
            let class = container.get_definition(id)?.class().ok_or_else(|| {
                Error::new(
                    ErrorKind::Other("LogicException".to_owned()),
                    format!("Service \"{id}\" should have a class."),
                )
            })?;
            let target = registry
                .class(&class)
                .and_then(|metadata| registry.find_method(&metadata, "_class"))
                .and_then(|(_, method)| method.returns)
                .and_then(|returned| Key::from_value(&returned))
                .ok_or_else(|| {
                    Error::logic(format!(
                        "Calling \"{class}::_class()\" needs PHP code to run; the class metadata must give its return value."
                    ))
                })?;
            services.insert(target, Value::from(Reference::new(id.as_str())));
        }
        let locator = ServiceLocatorTagPass::register(container, &services, None)?;

        container
            .find_definition(".zenstruck_foundry.in_memory.repository_registry")?
            .set_argument("$inMemoryRepositories", Value::from(locator));
        Ok(())
    }
}
