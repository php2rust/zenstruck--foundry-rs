//! Port of `NoPersistenceObjectsAutoCompleter`: the instantiable classes
//! of the PHP files of the project's `autoload.psr-4` directories.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/NoPersistenceObjectsAutoCompleter.php

use std::fs;
use std::path::Path;

use php2rs_compatibility_tools::value::json::{JsonError, decode_assoc};
use php2rs_compatibility_tools::value::reflection::MethodInfo;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use symfony_type_info::class_table::{self, ClassKind};

use crate::maker::text;

/// `Zenstruck\Foundry\Maker\Factory\NoPersistenceObjectsAutoCompleter`.
#[derive(Debug)]
pub struct NoPersistenceObjectsAutoCompleter {
    kernel_root_dir: String,
}

impl NoPersistenceObjectsAutoCompleter {
    /// `NoPersistenceObjectsAutoCompleter::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Maker\\Factory\\NoPersistenceObjectsAutoCompleter";

    /// `new NoPersistenceObjectsAutoCompleter($kernelRootDir)`.
    #[must_use]
    pub const fn new(kernel_root_dir: String) -> Self {
        Self { kernel_root_dir }
    }

    /// `getAutocompleteValues()`.
    ///
    /// # Errors
    ///
    /// A `JsonException` for an invalid `composer.json`; an
    /// `UnexpectedValueException` for a directory that cannot be read.
    pub fn get_autocomplete_values(&self) -> Result<Vec<String>, Thrown> {
        let mut classes = Vec::new();

        let autoload = self.autoload()?;
        let excluded_files: Vec<String> = array(&autoload, "files")
            .values()
            .filter_map(text)
            .map(|file| format!("{}/{file}", self.kernel_root_dir))
            .collect();

        for (namespace_prefix, root_fragment) in defined_namespaces(&autoload)? {
            let root_path = format!("{}/{root_fragment}", self.kernel_root_dir);
            let mut files = Vec::new();
            php_files(&root_path, &mut files)?;

            for path in files {
                if excluded_files.contains(&path) {
                    continue;
                }

                let normalized_path = path.replace('\\', "/");
                if normalized_path.contains("var/cache")
                    || normalized_path.contains("src/Test/Behat")
                {
                    continue;
                }

                // toPSR4()
                // /app/src/Bundle/Maker/Factory/NoPersistenceObjectsAutoCompleter.php => /Bundle/Maker/Factory/NoPersistenceObjectsAutoCompleter
                let relative = path.replace(&root_path, "").replace(".php", "");
                let class = format!("{namespace_prefix}{}", relative.replace('/', "\\"));

                if matches!(
                    class.as_str(),
                    "Zenstruck\\Foundry\\Proxy"
                        | "Zenstruck\\Foundry\\RepositoryProxy"
                        | "Zenstruck\\Foundry\\RepositoryAssertions"
                ) {
                    // do not load legacy Proxy: prevents deprecations in tests.
                    continue;
                }

                // remove all files which are not class / interface / traits
                // remove abstract classes / interfaces / traits
                if is_instantiable(&class) {
                    classes.push(class);
                }
            }
        }

        classes.sort();
        Ok(classes)
    }

    /// `getComposerConfiguration()['autoload'] ?? []`.
    fn autoload(&self) -> Result<PhpArray, Thrown> {
        let composer_config_file_path = format!("{}/composer.json", self.kernel_root_dir);
        if !Path::new(&composer_config_file_path).is_file() {
            return Ok(PhpArray::new());
        }

        let json = fs::read(&composer_config_file_path).unwrap_or_default();
        let config = decode_assoc(&json, 512, false).map_err(json_exception)?;
        Ok(config
            .as_array()
            .map_or_else(PhpArray::new, |config| array(config, "autoload")))
    }
}

/// The `JsonException` of `JSON_THROW_ON_ERROR`.
fn json_exception(error: JsonError) -> Thrown {
    Thrown::new("JsonException", error.message(), error.code())
}

/// `$array[$key] ?? []`.
fn array(array: &PhpArray, key: &str) -> PhpArray {
    array
        .get(&Key::from(key))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// `getDefinedNamespaces()`.
fn defined_namespaces(autoload: &PhpArray) -> Result<Vec<(String, String)>, Thrown> {
    let mut namespaces: Vec<(String, String)> = Vec::new();
    for (prefix, root_fragment) in array(autoload, "psr-4").iter() {
        let prefix = String::from_utf8_lossy(&prefix.bytes())
            .trim_matches('\\')
            .to_owned();
        let root_fragment = text(root_fragment)
            .filter(|_| root_fragment.as_array().is_none())
            .ok_or_else(|| {
                Thrown::new(
                    "TypeError",
                    format!(
                        "trim(): Argument #1 ($string) must be of type string, {} given",
                        root_fragment.debug_type()
                    ),
                    0,
                )
            })?
            .trim_matches('/')
            .to_owned();
        if let Some(known) = namespaces.iter_mut().find(|(known, _)| *known == prefix) {
            known.1 = root_fragment;
        } else {
            namespaces.push((prefix, root_fragment));
        }
    }
    Ok(namespaces)
}

/// The real paths of the `*.php` files in a directory and in the
/// directories in it (without the linked ones).
fn php_files(directory: &str, files: &mut Vec<String>) -> Result<(), Thrown> {
    let entries = fs::read_dir(directory).map_err(|e| {
        let reason = if Path::new(directory).exists() {
            e.to_string()
        } else {
            "No such file or directory".to_owned()
        };
        Thrown::new(
            "UnexpectedValueException",
            format!(
                "RecursiveDirectoryIterator::__construct({directory}): Failed to open directory: {reason}"
            ),
            0,
        )
    })?;
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            php_files(&path.to_string_lossy(), files)?;
        } else if path.as_os_str().to_string_lossy().ends_with(".php")
            && let Ok(real_path) = fs::canonicalize(&path)
        {
            files.push(real_path.to_string_lossy().into_owned());
        }
    }
    Ok(())
}

/// `(new \ReflectionClass($class))->isInstantiable()`, `false` for a
/// class that does not exist.
fn is_instantiable(class: &str) -> bool {
    class_table::get(class).is_some_and(|entry| {
        entry.kind == ClassKind::Class
            && !entry.source.is_abstract
            && entry.info.constructor().is_none_or(MethodInfo::is_public)
    })
}
