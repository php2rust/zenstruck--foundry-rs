//! Port of `PropertyLocator`: a property of a class or of one of its
//! parents.
//!
//! Upstream: zenstruck/foundry src/Object/PropertyLocator.php

use php2rust_doctrine_persistence::php_reflection::{ReflectionProperty, class_info};

/// `PropertyLocator::find($class, $name)`.
#[must_use]
pub fn find(class: &str, name: &str) -> Option<ReflectionProperty> {
    let mut current = Some(class.to_owned());
    let mut depth = 0;
    while let Some(name_of_class) = current {
        let info = class_info(&name_of_class)?;
        if info
            .properties()
            .iter()
            .any(|property| property.name() == name)
        {
            return ReflectionProperty::new(info.name(), name).ok();
        }
        depth += 1;
        current = info.parent().filter(|_| depth < 64).map(str::to_owned);
    }
    None
}
