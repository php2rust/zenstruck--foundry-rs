//! Port of `skeleton/Factory.tpl.php`: the file of a generated factory.
//!
//! Upstream: zenstruck/foundry skeleton/Factory.tpl.php

use std::fmt::{Error, Write as _};

use maker_bundle::{Template, TemplateVariables};
use php2rs_compatibility_tools::value::{PhpString, Thrown};

use super::make_factory_data::MakeFactoryData;

/// The template with its `$makeFactoryData`.
pub(super) struct FactoryTemplate(pub(super) MakeFactoryData);

impl Template for FactoryTemplate {
    fn name(&self) -> &'static str {
        "skeleton/Factory.tpl.php"
    }

    fn render(&self, variables: &TemplateVariables) -> Result<PhpString, Thrown> {
        let default_properties = self.0.get_default_properties()?;
        write(&self.0, variables, &default_properties)
            .map(PhpString::from)
            .map_err(|e| Thrown::new("RuntimeException", e.to_string(), 0))
    }
}

fn write(
    data: &MakeFactoryData,
    variables: &TemplateVariables,
    default_properties: &[(&str, &str)],
) -> Result<String, Error> {
    let factory = data.get_factory_class_short_name();
    let object = data.get_object_short_name();
    let hints = data.should_add_hints();
    let mut code = String::new();

    writeln!(code, "<?php\n\nnamespace {};\n", variables.namespace)?;
    for class in data.get_uses() {
        writeln!(code, "use {class};")?;
    }
    writeln!(code, "\n/**\n * @extends {factory}<{object}>")?;
    let methods = data.get_methods_php_doc();
    if !methods.is_empty() {
        code.push_str(" *\n");
        for method in &methods {
            writeln!(code, "{}", method.to_php_string(None))?;
        }
        code.push_str(" *\n");
        for method in &methods {
            let tool = data.static_analysis_tool();
            writeln!(code, "{}", method.to_php_string(Some(tool)))?;
        }
    }
    writeln!(
        code,
        " */\nfinal class {} extends {factory}\n{{",
        variables.class_name
    )?;

    if hints {
        code.push_str(CONSTRUCTOR);
    }
    write!(
        code,
        "    #[\\Override]
    public static function class(): string
    {{
        return {object}::class;
    }}

"
    )?;

    if hints {
        code.push_str(DEFAULTS_HINT);
    }
    writeln!(
        code,
        "    #[\\Override]
    protected function defaults(): array{}
    {{
        return [",
        if hints { "|callable" } else { "" }
    )?;
    for (name, value) in default_properties {
        writeln!(code, "            '{name}' => {value}")?;
    }
    code.push_str("        ];\n    }\n");

    if hints {
        write!(
            code,
            "
    /**
     * @see https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#initialization
     */
    #[\\Override]
    protected function initialize(): static
    {{
        return $this
            // ->afterInstantiate(function({object} ${}): void {{}})
        ;
    }}
",
            lcfirst(&object)
        )?;
    }
    code.push_str("}\n");
    Ok(code)
}

const CONSTRUCTOR: &str = "    /**
     * @see https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#factories-as-services
     *
     * @todo inject services if required
     */
    public function __construct()
    {
    }

";

const DEFAULTS_HINT: &str = "    /**
     * @see https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#model-factories
     *
     * @todo add your default values here
     */
";

/// `lcfirst($string)`.
pub(super) fn lcfirst(string: &str) -> String {
    let mut chars = string.chars();
    chars.next().map_or_else(String::new, |first| {
        format!("{}{}", first.to_ascii_lowercase(), chars.as_str())
    })
}
