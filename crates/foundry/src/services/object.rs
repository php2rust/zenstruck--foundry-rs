//! [`ServiceObject`]: a Foundry service as a PHP object of its class,
//! which holds the Rust object its constructor made.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "a service is shared by the container and the services that get it (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};

/// A Foundry service: the Rust object, as a PHP object of its class.
pub struct ServiceObject<T: ?Sized + Send + Sync + 'static> {
    class: String,
    interfaces: &'static [&'static str],
    inner: Arc<T>,
}

impl<T: ?Sized + Send + Sync + 'static> fmt::Debug for ServiceObject<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ServiceObject")
            .field("class", &self.class)
            .finish_non_exhaustive()
    }
}

impl<T: ?Sized + Send + Sync + 'static> ServiceObject<T> {
    /// The service of class `class` (which implements `interfaces`) over
    /// `inner`, as a value.
    pub fn value(
        class: impl Into<String>,
        interfaces: &'static [&'static str],
        inner: Arc<T>,
    ) -> Value {
        Value::new_object(Self {
            class: class.into(),
            interfaces,
            inner,
        })
    }

    /// The Rust object a value of this kind holds.
    #[must_use]
    pub fn of(value: &Value) -> Option<Arc<T>> {
        let object = value.as_object()?.downcast_ref::<Self>()?;
        Some(Arc::clone(&object.inner))
    }
}

impl<T: ?Sized + Send + Sync + 'static> PhpObject for ServiceObject<T> {
    fn class(&self) -> &str {
        &self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        let class = class.trim_start_matches('\\');
        self.interfaces
            .iter()
            .any(|i| i.eq_ignore_ascii_case(class))
    }
}
