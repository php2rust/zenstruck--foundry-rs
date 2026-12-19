//! The compiled containers of the process's kernels: PHP dumps the
//! container of a kernel class, environment and debug flag to the cache
//! directory, and the next kernel of the same configuration loads it. Here
//! the first kernel of a [`Configuration`] compiles its container, and the
//! next ones get a builder with the same compiled definitions, aliases and
//! parameters. The services are not shared: each kernel creates its own.
//! An empty file stands for PHP's dumped container: `Kernel` warms the
//! cache up only when that file is new.
//!
//! Upstream: none

use std::collections::HashMap;
use std::fs;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use symfony_dependency_injection::alias::Alias;
use symfony_dependency_injection::compiler::{CompilerPassInterface, Pass, PassType};
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::parameter_bag::ParameterBag;

use super::timing::{self, Phase};

/// What the container of a kernel depends on: the names of PHP's cache
/// directory and container class, and what the configuration reads from
/// the environment.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Configuration {
    /// `$kernel::class`.
    pub class: &'static str,
    /// `$environment`.
    pub environment: String,
    /// The options that are on (`debug`, `orm`...).
    pub options: Vec<&'static str>,
}

/// A container after its last compiler pass. `compile()`'s own last steps
/// (resolving and freezing the parameters) run again for each kernel.
struct Compiled {
    definitions: Vec<(String, Definition)>,
    aliases: Vec<(String, Alias)>,
    parameters: ParameterBag,
    removed_ids: Vec<String>,
}

static COMPILED: LazyLock<Mutex<HashMap<Configuration, Compiled>>> = LazyLock::new(Mutex::default);

#[expect(
    clippy::disallowed_methods,
    reason = "an entry is inserted whole, so a panic leaves the map usable"
)]
fn compiled() -> MutexGuard<'static, HashMap<Configuration, Compiled>> {
    COMPILED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The last compiler pass: keeps what the passes before it made.
struct KeepCompiledContainer {
    configuration: Configuration,
    compile: timing::Timer,
}

impl CompilerPassInterface for KeepCompiledContainer {
    fn class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\KeepCompiledContainer"
    }

    fn process(&mut self, container: &mut ContainerBuilder) -> Result<()> {
        let definitions: Vec<_> = container
            .get_definitions()
            .iter()
            .map(|(id, definition)| (id.to_owned(), definition.clone()))
            .collect();
        let aliases: Vec<_> = container
            .get_aliases()
            .iter()
            .map(|(id, alias)| (id.to_owned(), alias.clone()))
            .collect();
        let removed_ids = container
            .get_removed_ids()
            .keys()
            .map(str::to_owned)
            .collect();
        compiled().insert(
            self.configuration.clone(),
            Compiled {
                definitions,
                aliases,
                parameters: container.get_parameter_bag().clone(),
                removed_ids,
            },
        );
        let parameter = |name| {
            let value = container.get_parameter(name)?;
            Ok(value
                .to_php_string()
                .map_or_else(String::new, |s| s.to_string_lossy().into_owned()))
        };
        let build_dir: Result<String> = parameter("kernel.build_dir");
        let class: Result<String> = parameter("kernel.container_class");
        fs::write(format!("{}/{}.php", build_dir?, class?), b"").expect("the container's file");
        self.compile.stop();
        Ok(())
    }
}

/// A merge pass that does nothing: the kept container has the extensions'
/// services already.
struct NoPass;

impl CompilerPassInterface for NoPass {
    fn class(&self) -> &'static str {
        "Zenstruck\\Foundry\\Tests\\NoPass"
    }

    fn process(&mut self, _container: &mut ContainerBuilder) -> Result<()> {
        Ok(())
    }
}

/// Makes `container` the compiled container of `configuration`; `false`
/// when no kernel compiled it yet: its passes then keep it once it is
/// configured and compiled.
pub fn load(configuration: &Configuration, container: &mut ContainerBuilder) -> Result<bool> {
    let all = compiled();
    let Some(kept) = all.get(configuration) else {
        drop(all);
        container.add_compiler_pass(
            Pass::new(KeepCompiledContainer {
                configuration: configuration.clone(),
                compile: timing::start(Phase::Compile),
            }),
            PassType::AfterRemoving,
            i64::MIN,
        )?;
        return Ok(false);
    };

    let passes = container.get_compiler_pass_config();
    passes.set_merge_pass(Pass::new(NoPass));
    passes.set_before_optimization_passes(Vec::new());
    passes.set_optimization_passes(Vec::new());
    passes.set_before_removing_passes(Vec::new());
    passes.set_removing_passes(Vec::new());
    passes.set_after_removing_passes(Vec::new());

    *container.get_parameter_bag_mut() = kept.parameters.clone();
    container.set_definitions(kept.definitions.iter().cloned())?;
    container.set_aliases(kept.aliases.iter().cloned())?;
    for id in &kept.removed_ids {
        if !container.has_definition(id) && !container.has_alias(id) {
            container.register(id, None)?;
            container.remove_definition(id);
        }
    }
    drop(all);
    Ok(true)
}
