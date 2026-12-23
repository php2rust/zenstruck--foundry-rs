//! The makers' templates in askama give PHP's bytes: no escaping
//! (`escape = "none"`, as `<?= ?>` escapes nothing), the newline PHP
//! swallows after `?>` (the first line of `Story.tpl.php` is
//! `<?= "<?php\n" ?>`, followed by an empty line) and the file's last
//! newline, which askama drops from a template's source.
//!
//! The expected text is the file upstream's `MakeStoryTest` reads, which
//! PHP wrote; `Factory.tpl.php` is compared byte for byte with upstream's
//! expected files by `MakeFactoryTest`.
//!
//! Upstream: none

use foundry::maker::make_story::{STORY_TEMPLATE, StoryTemplate};
use maker_bundle::{Template as _, TemplateVariables};
use php_value::PhpString;

fn render(namespace: &str, class_name: &str) -> String {
    let variables = TemplateVariables {
        class_name: PhpString::from(class_name),
        namespace: PhpString::from(namespace),
        relative_path: PhpString::from("src/Story/FooBarStory.php"),
    };
    let rendered = StoryTemplate.render(&variables).expect("render()");
    rendered.to_string_lossy().into_owned()
}

#[test]
fn story_template_gives_php_bytes() {
    assert_eq!(
        "<?php

namespace App\\Story;

use Zenstruck\\Foundry\\Story;

final class FooBarStory extends Story
{
    public function build(): void
    {
        // TODO build your story here (https://symfony.com/bundles/ZenstruckFoundryBundle/current/index.html#stories)
    }
}
",
        render("App\\Story", "FooBarStory")
    );
}

#[test]
fn story_template_escapes_nothing() {
    let rendered = render("A<b>&\"c'", "D");
    assert!(rendered.contains("namespace A<b>&\"c';\n"), "{rendered}");
}

#[test]
fn story_template_keeps_upstreams_name() {
    assert_eq!("zenstruck/foundry/skeleton/Story.tpl.php", STORY_TEMPLATE);
    assert_eq!(STORY_TEMPLATE, StoryTemplate.name());
}
