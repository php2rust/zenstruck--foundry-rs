//! The `Zenstruck\Foundry\Maker\Factory` namespace: what `make:factory`
//! guesses and writes.
//!
//! Not ported: `LegacyORMDefaultPropertiesGuesser` (for Doctrine ORM 2).
//!
//! Upstream: none

pub mod default_properties_guesser;
pub mod doctrine_scalar_fields_default_properties_guesser;
pub mod factory_candidates_classes_extractor;
pub mod factory_class_map;
pub mod factory_generator;
pub mod faker_formatter_guesser;
pub mod make_factory_data;
pub mod make_factory_php_doc_method;
pub mod make_factory_query;
pub mod no_persistence_objects_auto_completer;
pub mod object_default_properties_guesser;
#[cfg(feature = "mongodb")]
pub mod odm_default_properties_guesser;
pub mod orm_default_properties_guesser;
mod template;

use php2rs_compatibility_tools::value::{Thrown, Value};

/// Whether the generated factories have the hints
/// (`make_factory.add_hints`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hints {
    /// The comments on what to do next, and empty methods.
    Add,
    /// The code only.
    Skip,
}

/// `$kernel->$method(...$arguments)` on the `kernel` service.
pub(super) fn kernel_method(
    kernel: &Value,
    method: &str,
    arguments: &[Value],
) -> Result<Value, Thrown> {
    kernel
        .as_object()
        .and_then(|kernel| kernel.call_method(method, arguments))
        .unwrap_or_else(|| {
            Err(Thrown::new(
                "Error",
                format!(
                    "Call to undefined method {}::{method}()",
                    kernel.debug_type()
                ),
                0,
            ))
        })
}
