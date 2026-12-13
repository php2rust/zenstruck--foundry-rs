//! The compiler passes of `Zenstruck\Foundry\...\DependencyInjection`.
//!
//! Upstream: none

pub mod as_fixture_story_compiler_pass;
pub mod in_memory_compiler_pass;

pub use as_fixture_story_compiler_pass::AsFixtureStoryCompilerPass;
pub use in_memory_compiler_pass::InMemoryCompilerPass;
