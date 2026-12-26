//! Port of `MakeFactoryPHPDocMethod`.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/MakeFactoryPHPDocMethod.php

use super::make_factory_data::{MakeFactoryData, StaticAnalysisTool};
use crate::maker::short_class_name;
use crate::persistence::repository_class::RepositoryClass;

/// What a documented method returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Returns {
    Object,
    Collection,
}

/// `Zenstruck\Foundry\Maker\Factory\MakeFactoryPHPDocMethod`.
#[derive(Debug, Clone)]
pub struct MakeFactoryPhpDocMethod {
    object_name: String,
    prototype: &'static str,
    returns: Returns,
    is_static: bool,
    repository: Option<RepositoryClass>,
    return_type_padding: usize,
}

impl MakeFactoryPhpDocMethod {
    /// `MakeFactoryPHPDocMethod::createAll($makeFactoryData)`.
    #[must_use]
    pub fn create_all(make_factory_data: &MakeFactoryData) -> Vec<Self> {
        let object_name = make_factory_data.get_object_short_name();
        let method = |prototype, returns| Self {
            object_name: object_name.clone(),
            prototype,
            returns,
            is_static: true,
            repository: None,
            return_type_padding: 0,
        };

        let mut methods = vec![
            Self {
                is_static: false,
                ..method("create(array|callable $attributes = [])", Returns::Object)
            },
            method("createOne(array $attributes = [])", Returns::Object),
            method(
                "createMany(int $number, array|callable $attributes = [])",
                Returns::Collection,
            ),
            method(
                "createSequence(iterable|callable $sequence)",
                Returns::Collection,
            ),
        ];

        if make_factory_data.is_persisted() {
            methods.extend([
                method("find(object|array|mixed $criteria)", Returns::Object),
                method("findOrCreate(array $attributes)", Returns::Object),
                method("first(string $sortBy = 'id')", Returns::Object),
                method("last(string $sortBy = 'id')", Returns::Object),
                method("random(array $attributes = [])", Returns::Object),
                method("randomOrCreate(array $attributes = [])", Returns::Object),
                method("all()", Returns::Collection),
                method("findBy(array $attributes)", Returns::Collection),
                method(
                    "randomRange(int $min, int $max, array $attributes = [])",
                    Returns::Collection,
                ),
                method(
                    "randomRangeOrCreate(int $min, int $max, array $attributes = [])",
                    Returns::Collection,
                ),
                method(
                    "randomSet(int $number, array $attributes = [])",
                    Returns::Collection,
                ),
            ]);

            if let Some(repository) = make_factory_data.get_repository_class() {
                methods.push(Self {
                    repository: Some(repository.clone()),
                    ..method("repository()", Returns::Object)
                });
            }
        }

        // align the prototypes in the "@method" annotations
        let return_type_padding = methods
            .iter()
            .map(|method| method.return_type().chars().count())
            .max()
            .unwrap_or_default();
        for method in &mut methods {
            method.return_type_padding = return_type_padding;
        }

        methods
    }

    /// `toString($staticAnalysisTool)`.
    #[must_use]
    pub fn to_php_string(&self, static_analysis_tool: Option<StaticAnalysisTool>) -> String {
        let is_static = if self.is_static { "static" } else { "      " };
        let prototype = self.prototype;
        static_analysis_tool.map_or_else(
            || {
                format!(
                    " * @method {is_static} {:<width$} {prototype}",
                    self.return_type(),
                    width = self.return_type_padding
                )
            },
            |tool| {
                format!(
                    " * @{}-method {is_static} {} {prototype}",
                    tool.as_str(),
                    self.generic_return_type()
                )
            },
        )
    }

    /// `sortValue()`.
    #[must_use]
    pub fn sort_value(&self) -> String {
        format!(
            "returnsCollection:{}, prototype:{}",
            u8::from(self.returns == Returns::Collection),
            self.prototype
        )
    }

    /// `returnType()`.
    fn return_type(&self) -> String {
        let object = &self.object_name;
        match (&self.repository, self.returns) {
            (Some(repository), _) => format!(
                "{}|ProxyRepositoryDecorator",
                short_class_name(&repository.name)
            ),
            (None, Returns::Collection) => format!("{object}[]|Proxy[]"),
            (None, Returns::Object) => format!("{object}|Proxy"),
        }
    }

    /// `returnType($staticAnalysisTool)`.
    fn generic_return_type(&self) -> String {
        let object = &self.object_name;
        match (&self.repository, self.returns) {
            (Some(repository), _) => format!(
                "ProxyRepositoryDecorator<{object}, {}<{object}>>",
                short_class_name(repository.kind.base_class())
            ),
            (None, Returns::Collection) => format!("list<{object}&Proxy<{object}>>"),
            (None, Returns::Object) => format!("{object}&Proxy<{object}>"),
        }
    }
}
