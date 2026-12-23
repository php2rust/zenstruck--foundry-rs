<?php

namespace {{ namespace }};

{% for use in uses -%}
use {{ use }};
{% endfor %}
/**
 * @extends {{ factory_class }}<{{ object }}>
{%- if !methods.is_empty() %}
 *
{%- for method in methods %}
{{ method }}
{%- endfor %}
 *
{%- for method in tool_methods %}
{{ method }}
{%- endfor %}
{%- endif %}
 */
final class {{ class_name }} extends {{ factory_class }}
{
{%- if add_hints %}
    /**
     * @see https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#factories-as-services
     *
     * @todo inject services if required
     */
    public function __construct()
    {
    }
{% endif %}
    #[\Override]
    public static function class(): string
    {
        return {{ object }}::class;
    }
{% if add_hints %}
    /**
     * @see https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#model-factories
     *
     * @todo add your default values here
     */
{%- endif %}
    #[\Override]
    protected function defaults(): array{% if add_hints %}|callable{% endif %}
    {
        return [
{%- for (name, value) in default_properties %}
            '{{ name }}' => {{ value }}
{%- endfor %}
        ];
    }
{%- if add_hints %}

    /**
     * @see https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#initialization
     */
    #[\Override]
    protected function initialize(): static
    {
        return $this
            // ->afterInstantiate(function({{ object }} ${{ object_lcfirst }}): void {})
        ;
    }
{%- endif %}
}
{# askama drops the last newline of a template: this line keeps the one above #}
