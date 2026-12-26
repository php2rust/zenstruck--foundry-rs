//! The `Zenstruck\Foundry\Maker` namespace: the `make:factory` and
//! `make:story` commands of symfony/maker-bundle.
//!
//! The commands write PHP classes, as upstream's do. What PHP's
//! reflection says of the application's classes comes from
//! [`symfony_type_info::class_table`]: the application declares there the
//! classes and the enums that it makes factories for.
//!
//! Upstream: none

pub mod factory;
pub mod make_factory;
pub mod make_story;
pub mod namespace_guesser;

use maker_bundle::Str;
use php2rs_compatibility_tools::value::Value;
use symfony_console::exception::Result;
use symfony_console::input::input::Input;

pub use self::make_factory::MakeFactory;
pub use self::make_story::MakeStory;
pub use self::namespace_guesser::NamespaceGuesser;

/// `Str::getNamespace($class)`.
fn namespace_of(class: &str) -> String {
    Str::get_namespace(class.as_bytes())
        .to_string_lossy()
        .into_owned()
}

/// `Str::getShortClassName($class)`.
fn short_class_name(class: &str) -> String {
    Str::get_short_class_name(class.as_bytes())
        .to_string_lossy()
        .into_owned()
}

/// A `?string` value.
fn text(value: &Value) -> Option<String> {
    value
        .to_php_string()
        .filter(|_| !value.is_null())
        .map(|s| s.to_string_lossy().into_owned())
}

/// `(bool) $input->getOption($name)`.
fn flag(input: &Input, name: &str) -> Result<bool> {
    Ok(input.get_option(name)?.is_truthy())
}
