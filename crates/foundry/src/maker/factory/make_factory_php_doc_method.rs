//! Port of `MakeFactoryPHPDocMethod`: an `@method` annotation of a factory.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/MakeFactoryPHPDocMethod.php

use maker_bundle::Str;
use php_value::PhpString;

use super::make_factory_data::{MakeFactoryData, Repository, StaticAnalysisTool};

/// `bool $returnsCollection`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Returns {
    One,
    Collection,
}

/// `Zenstruck\Foundry\Maker\Factory\MakeFactoryPHPDocMethod`.
#[derive(Debug, Clone)]
pub struct MakeFactoryPhpDocMethod {
    object_name: PhpString,
    prototype: &'static str,
    returns: Returns,
    is_static: bool,
    repository: Option<Repository>,
    return_type_padding: usize,
}

const METHODS: [(&str, Returns); 4] = [
    ("create(array|callable $attributes = [])", Returns::One),
    ("createOne(array $attributes = [])", Returns::One),
    (
        "createMany(int $number, array|callable $attributes = [])",
        Returns::Collection,
    ),
    (
        "createSequence(iterable|callable $sequence)",
        Returns::Collection,
    ),
];

const PERSISTED_METHODS: [(&str, Returns); 11] = [
    ("find(object|array|mixed $criteria)", Returns::One),
    ("findOrCreate(array $attributes)", Returns::One),
    ("first(string $sortBy = 'id')", Returns::One),
    ("last(string $sortBy = 'id')", Returns::One),
    ("random(array $attributes = [])", Returns::One),
    ("randomOrCreate(array $attributes = [])", Returns::One),
    ("all()", Returns::Collection),
    ("findBy(array $attributes)", Returns::Collection),
    (
        "randomRange(int $min, int $max, array $attributes = [])",
        Returns::Collection,
    ),
    (
        "randomRangeOrCreate(int $min, int $max, array $attributes = [])",
        Returns::Collection,
    ),
    (
        "randomSet(int $number, array $attributes = [])",
        Returns::Collection,
    ),
];

impl MakeFactoryPhpDocMethod {
    fn new(object_name: &PhpString, prototype: &'static str, returns: Returns) -> Self {
        Self {
            object_name: object_name.clone(),
            prototype,
            returns,
            // $factory->create() is the one that is not static
            is_static: !prototype.starts_with("create("),
            repository: None,
            return_type_padding: 0,
        }
    }

    /// `createAll($makeFactoryData)`.
    #[must_use]
    pub fn create_all(make_factory_data: &MakeFactoryData) -> Vec<Self> {
        let object_name = make_factory_data.get_object_short_name();
        let method = |(prototype, returns): (&'static str, Returns)| {
            Self::new(&object_name, prototype, returns)
        };

        let mut methods: Vec<Self> = METHODS.into_iter().map(method).collect();

        if make_factory_data.is_persisted() {
            methods.extend(PERSISTED_METHODS.into_iter().map(method));

            if let Some(repository) = make_factory_data.get_repository() {
                methods.push(Self {
                    repository: Some(repository.clone()),
                    ..Self::new(&object_name, "repository()", Returns::One)
                });
            }
        }

        // align the prototypes in the "@method" annotations
        let return_type_padding = methods
            .iter()
            .map(|method| method.return_type(None).chars().count())
            .max()
            .unwrap_or_default();
        for method in &mut methods {
            method.return_type_padding = return_type_padding;
        }

        methods
    }

    /// `toString($staticAnalysisTool)`.
    #[must_use]
    pub fn to_annotation(&self, static_analysis_tool: Option<StaticAnalysisTool>) -> String {
        let r#static = if self.is_static { "static" } else { "      " };
        let prototype = self.prototype;
        match static_analysis_tool {
            Some(tool) => format!(
                " * @{}-method {} {} {prototype}",
                tool.as_str(),
                r#static,
                self.return_type(static_analysis_tool)
            ),
            None => {
                // str_pad() counts bytes
                let mut return_type = self.return_type(None);
                let missing = self.return_type_padding.saturating_sub(return_type.len());
                return_type.push_str(&" ".repeat(missing));
                format!(" * @method {} {return_type} {prototype}", r#static)
            }
        }
    }

    /// `sortValue()`.
    #[must_use]
    pub fn sort_value(&self) -> String {
        format!(
            "returnsCollection:{}, prototype:{}",
            match self.returns {
                Returns::Collection => "1",
                Returns::One => "0",
            },
            self.prototype
        )
    }

    /// `returnType($staticAnalysisTool)`.
    fn return_type(&self, static_analysis_tool: Option<StaticAnalysisTool>) -> String {
        let object = &self.object_name;

        if let Some(repository) = &self.repository {
            return if static_analysis_tool.is_none() {
                format!(
                    "{}|ProxyRepositoryDecorator",
                    Str::get_short_class_name(repository.name.as_bytes())
                )
            } else if repository.is_document_repository {
                format!("ProxyRepositoryDecorator<{object}, DocumentRepository<{object}>>")
            } else {
                format!("ProxyRepositoryDecorator<{object}, EntityRepository<{object}>>")
            };
        }

        match (self.returns, static_analysis_tool.is_some()) {
            (Returns::Collection, true) => format!("list<{object}&Proxy<{object}>>"),
            (Returns::Collection, false) => format!("{object}[]|Proxy[]"),
            (Returns::One, true) => format!("{object}&Proxy<{object}>"),
            (Returns::One, false) => format!("{object}|Proxy"),
        }
    }
}
