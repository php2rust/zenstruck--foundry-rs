//! Port of `ArrayFactory`: a factory of arrays ([`FactoryKind::Array`]).
//!
//! [`FactoryKind::Array`]: crate::factory::FactoryKind::Array
//!
//! Upstream: zenstruck/foundry src/ArrayFactory.php

use php2rs_compatibility_tools::value::{PhpArray, Thrown};

use crate::factory::{Attributes, Factory};

impl Factory {
    /// `ArrayFactory::create($attributes)`.
    pub(crate) fn array_create(&self, attributes: Attributes) -> Result<PhpArray, Thrown> {
        self.normalize_parameters(&self.normalize_attributes(attributes)?)
    }
}
