<?php

namespace {{ namespace }};

use Zenstruck\Foundry\Story;

final class {{ class_name }} extends Story
{
    public function build(): void
    {
        // TODO build your story here (https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#stories)
    }
}
{# askama drops the last newline of a template: this line keeps the one above #}
