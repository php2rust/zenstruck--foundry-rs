//! Port of `Instantiator`: makes the object of a factory from its
//! parameters, then gives the rest to the [`Hydrator`].
//!
//! PHP reads the parameters of a constructor, a named constructor or a
//! closure by reflection. The port's class registry knows the methods of
//! a class, not their parameters: the parameters of a constructor come
//! from [`register_constructor`], and a static method (a named
//! constructor) is declared with its parameters and body by
//! [`register_static_method`], which the code that declares the class
//! calls (as it registers the body of `__construct()` with
//! `php2rs_doctrine_orm::object`). A closure is a [`Callable`]: its
//! parameters and its body.
//!
//! A configured instantiator is an `Instantiator` or any callable
//! (`Instantiator|callable`): an [`InstantiatorCallable`].
//!
//! Upstream: zenstruck/foundry src/Object/Instantiator.php

#![expect(
    clippy::disallowed_types,
    reason = "a callable is shared by the instantiator's clones (Arc), as PHP shares closures"
)]

use std::fmt;
use std::sync::{Arc, RwLock};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_orm::object::{construct, find_method};
use php2rs_doctrine_persistence::php_reflection::{MethodInfo, ReflectionClass, class_info};

use super::hydrator::Hydrator;
use crate::exception::{logic, not_ported};
use crate::lazy_value::ForceValue;
use crate::poison::ignore_poison;

/// A parameter of a function (`ReflectionParameter`).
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
            default: None,
        }
    }

    /// `isOptional()`: a default value or variadic.
    #[must_use]
    pub const fn is_optional(&self) -> bool {
        self.variadic || self.default.is_some()
    }
}

/// The body of a function: what it returns for its arguments.
pub type Body = Arc<dyn Fn(&[Value]) -> Result<Value, Thrown> + Send + Sync>;

/// A PHP function with what reflection reads of it
/// (`ReflectionFunction` of a closure, `ReflectionMethod` of a static
/// method): its name, its parameters and its body.
#[derive(Clone)]
pub struct Callable {
    /// `$function->name`: `{closure}` for a closure.
    pub name: String,
    /// `getParameters()`.
    pub parameters: Vec<Parameter>,
    /// The body.
    pub body: Body,
}

impl fmt::Debug for Callable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Callable")
            .field("name", &self.name)
            .field("parameters", &self.parameters)
            .finish_non_exhaustive()
    }
}

impl Callable {
    /// A closure (`static fn(...) => ...`).
    pub fn closure(
        parameters: Vec<Parameter>,
        body: impl Fn(&[Value]) -> Result<Value, Thrown> + Send + Sync + 'static,
    ) -> Self {
        Self {
            name: "{closure}".to_owned(),
            parameters,
            body: Arc::new(body),
        }
    }

    /// `$function->getNumberOfRequiredParameters()`.
    #[must_use]
    pub fn number_of_required_parameters(&self) -> usize {
        self.parameters
            .iter()
            .rposition(|parameter| !parameter.is_optional())
            .map_or(0, |last| last + 1)
    }
}

/// A declared method of a class: its parameters, and its body for a
/// static method.
#[derive(Clone)]
struct Method {
    class: String,
    name: String,
    parameters: Vec<Parameter>,
    body: Option<Body>,
}

static METHODS: RwLock<Vec<Method>> = RwLock::new(Vec::new());

/// Declares a method's parameters, and its body for a static method.
fn register(class: &str, name: &str, parameters: Vec<Parameter>, body: Option<Body>) {
    let mut methods = METHODS.write().unwrap_or_else(ignore_poison);
    methods.retain(|known| {
        !(known.class.eq_ignore_ascii_case(class) && known.name.eq_ignore_ascii_case(name))
    });
    methods.push(Method {
        class: class.to_owned(),
        name: name.to_owned(),
        parameters,
        body,
    });
}

/// The registered method of a class itself (not of its parents).
fn registered(class: &str, name: &str) -> Option<Method> {
    METHODS
        .read()
        .unwrap_or_else(ignore_poison)
        .iter()
        .find(|known| {
            known.class.eq_ignore_ascii_case(class) && known.name.eq_ignore_ascii_case(name)
        })
        .cloned()
}

/// Declares the parameters of `$class::__construct()`.
pub fn register_constructor(class: &str, parameters: Vec<Parameter>) {
    register(class, "__construct", parameters, None);
}

/// Declares the static method `$class::$method()`: its parameters and
/// its body (the class must declare the method, static, in the class
/// registry).
pub fn register_static_method(
    class: &str,
    method: &str,
    parameters: Vec<Parameter>,
    body: impl Fn(&[Value]) -> Result<Value, Thrown> + Send + Sync + 'static,
) {
    register(class, method, parameters, Some(Arc::new(body)));
}

/// `$class::$method(...)`: the first-class callable of a registered
/// static method of the class or of a parent.
///
/// # Errors
///
/// PHP's `Error` when the class has no such method.
pub fn static_method(class: &str, method: &str) -> Result<Callable, Thrown> {
    let (declaring, info) = declared_method(class, method).ok_or_else(|| {
        Thrown::new(
            "Error",
            format!("Call to undefined method {class}::{method}()"),
            0,
        )
    })?;
    match registered(&declaring, info.name()) {
        Some(Method {
            name,
            parameters,
            body: Some(body),
            ..
        }) => Ok(Callable {
            name,
            parameters,
            body,
        }),
        _ => Err(not_ported(&format!(
            "The body of \"{declaring}::{}()\" (it is not registered)",
            info.name()
        ))),
    }
}

/// The method of a class or of its nearest parent that declares it, with
/// the class that declares it.
fn declared_method(class: &str, method: &str) -> Option<(String, MethodInfo)> {
    let mut current = Some(class.to_owned());
    let mut depth = 0;
    while let Some(name) = current {
        let info = class_info(&name)?;
        if let Some(declared) = info
            .methods()
            .iter()
            .find(|known| known.name().eq_ignore_ascii_case(method))
        {
            return Some((info.name().to_owned(), declared.clone()));
        }
        depth += 1;
        current = info.parent().filter(|_| depth < 64).map(str::to_owned);
    }
    None
}

/// The mode of an instantiator (`string|\Closure $mode`).
#[derive(Debug, Clone)]
enum Mode {
    /// `self::WITH_CONSTRUCTOR`.
    WithConstructor,
    /// `self::WITHOUT_CONSTRUCTOR`.
    WithoutConstructor,
    /// The name of a named constructor.
    Named(String),
    /// `Instantiator::use($factory)`.
    Use(Callable),
}

/// What makes the object (`\ReflectionFunction|\ReflectionMethod`).
enum Factory {
    /// The class's constructor.
    Constructor(Vec<Parameter>),
    /// A named constructor or a closure.
    Function(Callable),
}

impl Factory {
    fn name(&self) -> &str {
        match self {
            Self::Constructor(_) => "__construct",
            Self::Function(callable) => &callable.name,
        }
    }

    fn parameters(&self) -> &[Parameter] {
        match self {
            Self::Constructor(parameters) => parameters,
            Self::Function(callable) => &callable.parameters,
        }
    }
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

    /// `Instantiator::namedConstructor($method)`.
    #[must_use]
    pub fn named_constructor(method: &str) -> Self {
        Self::new(Mode::Named(method.to_owned()))
    }

    /// `Instantiator::use($factory)`.
    #[must_use]
    pub fn use_callable(factory: Callable) -> Self {
        Self::new(Mode::Use(factory))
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
    /// A `LogicException` for a missing argument or a bad named
    /// constructor, or what the constructor or the hydrator throws.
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

        if matches!(self.mode, Mode::WithoutConstructor) {
            return ref_class.new_instance_without_constructor();
        }

        let Some(factory) = self.factory_for(&ref_class)? else {
            return construct(ref_class.get_name(), &[]);
        };

        let mut arguments: Vec<Value> = Vec::new();

        for parameter in factory.parameters() {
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

            // a variadic parameter has no default value (isDefaultValueAvailable())
            if let Some(default) = &parameter.default {
                arguments.push(default.clone());
                continue;
            }

            return Err(logic(format!(
                "Missing required argument \"{}\" for \"{class}::{}()\".",
                parameter.name,
                factory.name()
            )));
        }

        let arguments: Vec<Value> = arguments.iter().map(ForceValue::unwrap).collect();

        let callable = match factory {
            Factory::Constructor(_) => return construct(ref_class.get_name(), &arguments),
            Factory::Function(callable) => callable,
        };

        let object = (callable.body)(&arguments)?;
        match object {
            Value::Object(object) if object.instance_of(class) => Ok(object),
            _ => Err(logic(format!(
                "Named constructor \"{}\" for \"{class}\" must return an instance of \"{class}\".",
                callable.name
            ))),
        }
    }

    /// `factoryFor($class)`.
    fn factory_for(&self, class: &ReflectionClass) -> Result<Option<Factory>, Thrown> {
        match &self.mode {
            Mode::Use(callable) => Ok(Some(Factory::Function(callable.clone()))),
            Mode::WithConstructor => {
                Ok(constructor_for(class.get_name())?.map(Factory::Constructor))
            }
            Mode::Named(name) => named_constructor_for(class, name).map(Some),
            Mode::WithoutConstructor => Ok(None),
        }
    }
}

/// `namedConstructorFor($class, $name)`.
fn named_constructor_for(class: &ReflectionClass, name: &str) -> Result<Factory, Thrown> {
    let Ok(method) = class.get_method(name) else {
        return Err(logic(format!(
            "Named constructor \"{name}\" for \"{}\" does not exist.",
            class.get_name()
        )));
    };

    if !method.is_public() {
        return Err(logic(format!(
            "Named constructor \"{name}\" for \"{}\" is not public.",
            class.get_name()
        )));
    }

    if !method.is_static() {
        return Err(logic(format!(
            "Named constructor \"{name}\" for \"{}\" is not static.",
            class.get_name()
        )));
    }

    static_method(class.get_name(), method.name()).map(Factory::Function)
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
        if let Some(method) = registered(info.name(), "__construct") {
            return Ok(Some(method.parameters));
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

/// The instantiator of a factory or of the configuration
/// (`Instantiator|callable`): called with the parameters and the class.
#[derive(Clone)]
pub enum InstantiatorCallable {
    /// An `Instantiator`.
    Instantiator(Instantiator),
    /// Another callable: `($parameters, $class)`.
    Callable(InstantiateFn),
}

/// A callable instantiator: `($parameters, $class)`.
pub type InstantiateFn = Arc<dyn Fn(&PhpArray, &str) -> Result<Object, Thrown> + Send + Sync>;

impl fmt::Debug for InstantiatorCallable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Instantiator(instantiator) => {
                f.debug_tuple("Instantiator").field(instantiator).finish()
            }
            Self::Callable(_) => f.write_str("Callable"),
        }
    }
}

impl From<Instantiator> for InstantiatorCallable {
    fn from(instantiator: Instantiator) -> Self {
        Self::Instantiator(instantiator)
    }
}

impl InstantiatorCallable {
    /// A callable instantiator.
    pub fn callable(
        callable: impl Fn(&PhpArray, &str) -> Result<Object, Thrown> + Send + Sync + 'static,
    ) -> Self {
        Self::Callable(Arc::new(callable))
    }

    /// `$instantiator($parameters, $class)`.
    ///
    /// # Errors
    ///
    /// What the instantiator throws.
    pub fn invoke(&self, parameters: &PhpArray, class: &str) -> Result<Object, Thrown> {
        match self {
            Self::Instantiator(instantiator) => instantiator.invoke(parameters, class),
            Self::Callable(callable) => callable(parameters, class),
        }
    }
}
