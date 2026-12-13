//! Port of `Instantiator`: makes the object of a factory from its
//! parameters, then gives the rest to the [`Hydrator`].
//!
//! PHP reads the constructor's parameters by reflection. The port's
//! class registry knows the methods of a class, not their parameters:
//! the parameters of a constructor come from [`register_constructor`],
//! which the code that declares the class calls (as it registers the
//! body of `__construct()` with `php2rust_doctrine_orm::object`).
//!
//! Not ported: named constructors (`namedConstructor()`) and
//! `Instantiator::use()`.
//!
//! Upstream: zenstruck/foundry src/Object/Instantiator.php

use std::sync::RwLock;

use php_value::{Key, Object, PhpArray, Thrown, Value};
use php2rust_doctrine_orm::object::{construct, find_method};
use php2rust_doctrine_persistence::php_reflection::{ReflectionClass, class_info};

use super::hydrator::Hydrator;
use crate::exception::{logic, not_ported};
use crate::lazy_value::ForceValue;
use crate::poison::ignore_poison;

/// A parameter of a constructor (`ReflectionParameter`).
#[derive(Debug, Clone)]
pub struct Parameter {
    /// `$parameter->name`.
    pub name: String,
    /// `$parameter->isVariadic()`.
    pub variadic: bool,
    /// `$parameter->getDefaultValue()`, when `isDefaultValueAvailable()`.
    pub default: Option<Value>,
}

impl Parameter {
    /// A required parameter.
    #[must_use]
    pub fn required(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            variadic: false,
            default: None,
        }
    }

    /// An optional parameter with its default value.
    #[must_use]
    pub fn optional(name: impl Into<String>, default: Value) -> Self {
        Self {
            name: name.into(),
            variadic: false,
            default: Some(default),
        }
    }

    /// A variadic parameter (`...$name`).
    #[must_use]
    pub fn variadic(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            variadic: true,
            default: Some(Value::Array(PhpArray::new())),
        }
    }
}

static CONSTRUCTORS: RwLock<Vec<(String, Vec<Parameter>)>> = RwLock::new(Vec::new());

/// Declares the parameters of `$class::__construct()`.
pub fn register_constructor(class: &str, parameters: Vec<Parameter>) {
    let mut constructors = CONSTRUCTORS.write().unwrap_or_else(ignore_poison);
    constructors.retain(|(known, _)| !known.eq_ignore_ascii_case(class));
    constructors.push((class.to_owned(), parameters));
}

/// The registered parameters of a class's own constructor.
fn registered(class: &str) -> Option<Vec<Parameter>> {
    CONSTRUCTORS
        .read()
        .unwrap_or_else(ignore_poison)
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(class))
        .map(|(_, parameters)| parameters.clone())
}

/// The mode of an instantiator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// `self::WITH_CONSTRUCTOR`.
    WithConstructor,
    /// `self::WITHOUT_CONSTRUCTOR`.
    WithoutConstructor,
}

/// `Zenstruck\Foundry\Object\Instantiator`.
#[derive(Debug, Clone)]
pub struct Instantiator {
    mode: Mode,
    hydrator: Hydrator,
    hydration: bool,
}

impl Instantiator {
    /// `Instantiator::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\Object\\Instantiator";

    fn new(mode: Mode) -> Self {
        Self {
            mode,
            hydrator: Hydrator::default(),
            hydration: true,
        }
    }

    /// `Instantiator::withConstructor()`.
    #[must_use]
    pub fn with_constructor() -> Self {
        Self::new(Mode::WithConstructor)
    }

    /// `Instantiator::withoutConstructor()`.
    #[must_use]
    pub fn without_constructor() -> Self {
        Self::new(Mode::WithoutConstructor)
    }

    /// `allowExtra(...$parameters)`.
    #[must_use]
    pub fn allow_extra(&self, parameters: &[&str]) -> Self {
        let mut clone = self.clone();
        clone.hydrator = clone.hydrator.allow_extra(parameters);
        clone.hydration = true;
        clone
    }

    /// `alwaysForce(...$properties)`.
    #[must_use]
    pub fn always_force(&self, properties: &[&str]) -> Self {
        let mut clone = self.clone();
        clone.hydrator = clone.hydrator.always_force(properties);
        clone.hydration = true;
        clone
    }

    /// `enableHydration()`.
    #[must_use]
    pub fn enable_hydration(&self) -> Self {
        let mut clone = self.clone();
        clone.hydration = true;
        clone
    }

    /// `disableHydration()`.
    #[must_use]
    pub fn disable_hydration(&self) -> Self {
        let mut clone = self.clone();
        clone.hydration = false;
        clone
    }

    /// `hydrator()`.
    #[must_use]
    pub const fn hydrator(&self) -> &Hydrator {
        &self.hydrator
    }

    /// `__invoke($parameters, $class)`.
    ///
    /// # Errors
    ///
    /// A `LogicException` for a missing argument, or what the
    /// constructor or the hydrator throws.
    pub fn invoke(&self, parameters: &PhpArray, class: &str) -> Result<Object, Thrown> {
        let mut parameters = parameters.clone();
        let object = self.instantiate(&mut parameters, class)?;

        if self.hydration {
            self.hydrator.invoke(&object, &parameters)?;
        }
        Ok(object)
    }

    /// `instantiate(&$parameters, $class)`.
    fn instantiate(&self, parameters: &mut PhpArray, class: &str) -> Result<Object, Thrown> {
        let ref_class = ReflectionClass::new(class)?;

        if self.mode == Mode::WithoutConstructor {
            return ref_class.new_instance_without_constructor();
        }

        let Some(factory) = constructor_for(ref_class.get_name())? else {
            return construct(ref_class.get_name(), &[]);
        };

        let mut arguments: Vec<Value> = Vec::new();

        for parameter in factory {
            let key = Key::from(parameter.name.as_str());
            if let Some(value) = parameters.remove(&key) {
                if parameter.variadic {
                    let Value::Array(values) = value else {
                        return Err(Thrown::new(
                            "AssertionError",
                            "assert(\\is_array($parameters[$parameter->name]))",
                            1,
                        ));
                    };
                    arguments.extend(values.values().cloned());
                } else {
                    arguments.push(value);
                }
                continue;
            }

            if let Some(default) = parameter.default {
                arguments.push(default);
                continue;
            }

            return Err(logic(format!(
                "Missing required argument \"{}\" for \"{class}::__construct()\".",
                parameter.name
            )));
        }

        let arguments: Vec<Value> = arguments.iter().map(ForceValue::unwrap).collect();
        construct(ref_class.get_name(), &arguments)
    }
}

/// `constructorFor($class)`: the parameters of the constructor of the
/// class or of its nearest parent that declares one.
fn constructor_for(class: &str) -> Result<Option<Vec<Parameter>>, Thrown> {
    let mut current = Some(class.to_owned());
    let mut depth = 0;
    while let Some(name) = current {
        let Some(info) = class_info(&name) else {
            break;
        };
        let declared = info
            .methods()
            .iter()
            .find(|method| method.name().eq_ignore_ascii_case("__construct"));
        if let Some(method) = declared
            && !method.is_public()
        {
            return Err(logic(format!("Constructor for \"{class}\" is not public.")));
        }
        if let Some(parameters) = registered(info.name()) {
            return Ok(Some(parameters));
        }
        if declared.is_some() {
            return Err(not_ported(&format!(
                "Reading the parameters of \"{}::__construct()\" (they are not registered)",
                info.name()
            )));
        }
        depth += 1;
        current = info.parent().filter(|_| depth < 64).map(str::to_owned);
    }
    // A body registered without a declared method still runs as the
    // constructor: its parameters must be known too.
    if find_method(class, "__construct").is_some() {
        return Err(not_ported(&format!(
            "Reading the parameters of \"{class}::__construct()\" (they are not registered)"
        )));
    }
    Ok(None)
}
