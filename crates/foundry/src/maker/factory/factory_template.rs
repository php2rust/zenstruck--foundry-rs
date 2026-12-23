//! `skeleton/Factory.tpl.php`, the template of a factory, compiled in with
//! askama. Its output is PHP's byte for byte: askama escapes nothing here
//! (`escape = "none"`), and the template's whitespace control gives the
//! newlines PHP swallows after `?>`.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry skeleton/Factory.tpl.php

use askama::Template as _;
use maker_bundle::{Template, TemplateVariables};
use php_value::string::lcfirst;
use php_value::{PhpString, Thrown};

use super::make_factory_data::MakeFactoryData;

/// The template's name, as upstream's maker gives it.
pub const FACTORY_TEMPLATE: &str = "zenstruck/foundry/skeleton/Factory.tpl.php";

/// The variables of the template.
#[derive(askama::Template)]
#[template(path = "Factory.tpl.php", escape = "none")]
struct Skeleton<'a> {
    namespace: &'a str,
    class_name: &'a str,
    uses: Vec<String>,
    factory_class: &'a str,
    object: &'a str,
    object_lcfirst: &'a str,
    /// The `@method` annotations.
    methods: Vec<String>,
    /// The `@phpstan-method` (or `@psalm-method`) annotations.
    tool_methods: Vec<String>,
    add_hints: bool,
    default_properties: Vec<(&'a str, &'a str)>,
}

/// `skeleton/Factory.tpl.php` with `['makeFactoryData' => $makeFactoryData]`.
#[derive(Debug)]
pub struct FactoryTemplate {
    make_factory_data: MakeFactoryData,
}

impl FactoryTemplate {
    /// The template of the factory `make_factory_data` describes.
    #[must_use]
    pub const fn new(make_factory_data: MakeFactoryData) -> Self {
        Self { make_factory_data }
    }
}

impl Template for FactoryTemplate {
    fn name(&self) -> &str {
        FACTORY_TEMPLATE
    }

    fn render(&self, variables: &TemplateVariables) -> Result<PhpString, Thrown> {
        let data = &self.make_factory_data;
        let methods = data.get_methods_php_doc();
        let tool = data.static_analysis_tool();
        let object = data.get_object_short_name();
        let object = object.to_string_lossy();
        let object_lcfirst = String::from_utf8_lossy(&lcfirst(object.as_bytes())).into_owned();
        let factory_class = data.get_factory_class_short_name();
        let namespace = variables.namespace.to_string_lossy();
        let class_name = variables.class_name.to_string_lossy();

        Skeleton {
            namespace: &namespace,
            class_name: &class_name,
            uses: data.get_uses(),
            factory_class: &factory_class.to_string_lossy(),
            object: &object,
            object_lcfirst: &object_lcfirst,
            methods: methods
                .iter()
                .map(|method| method.to_annotation(None))
                .collect(),
            tool_methods: methods
                .iter()
                .map(|method| method.to_annotation(Some(tool)))
                .collect(),
            add_hints: data.should_add_hints(),
            default_properties: data.get_default_properties(),
        }
        .render()
        .map(PhpString::from)
        .map_err(|e| Thrown::new("Error", e.to_string(), 0))
    }
}
