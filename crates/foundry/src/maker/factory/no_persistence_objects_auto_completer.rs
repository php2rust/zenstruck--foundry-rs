//! Port of `NoPersistenceObjectsAutoCompleter`: the instantiable classes
//! of the project's PSR-4 directories, which `make:factory
//! --no-persistence` offers.
//!
//! A class is one the container's class registry declares
//! ([`Classes`]): PHP loads the file to know.
//!
//! zenstruck/foundry source copyright (c) Kevin Bond; distributed under MIT.
//!
//! Upstream: zenstruck/foundry src/Maker/Factory/NoPersistenceObjectsAutoCompleter.php

use std::fs;
use std::path::{Path, PathBuf};

use php_value::json::decode::decode_assoc;
use php_value::{Key, PhpArray, Thrown, Value};

use crate::maker::classes::{Classes, is_instantiable};

/// `Zenstruck\Foundry\Maker\Factory\NoPersistenceObjectsAutoCompleter`.
#[derive(Debug, Clone)]
pub struct NoPersistenceObjectsAutoCompleter {
    classes: Classes,
    kernel_root_dir: String,
}

impl NoPersistenceObjectsAutoCompleter {
    /// `NoPersistenceObjectsAutoCompleter::class`.
    pub const CLASS: &'static str =
        "Zenstruck\\Foundry\\Maker\\Factory\\NoPersistenceObjectsAutoCompleter";

    /// `new NoPersistenceObjectsAutoCompleter($kernelRootDir)`.
    #[must_use]
    pub const fn new(classes: Classes, kernel_root_dir: String) -> Self {
        Self {
            classes,
            kernel_root_dir,
        }
    }

    /// `getAutocompleteValues()`.
    ///
    /// # Errors
    ///
    /// A `JsonException` for an invalid composer.json, an
    /// `UnexpectedValueException` for a directory that cannot be read.
    pub fn get_autocomplete_values(&self) -> Result<Vec<String>, Thrown> {
        let mut classes = Vec::new();

        let composer_config = self.get_composer_configuration()?;
        let excluded_files = self.excluded_files(&composer_config);

        for (namespace_prefix, root_fragment) in Self::get_defined_namespaces(&composer_config) {
            let root_path = format!("{}/{root_fragment}", self.kernel_root_dir);

            for php_file in php_files(Path::new(&root_path))? {
                let Ok(real_path) = fs::canonicalize(&php_file) else {
                    continue;
                };
                let real_path = real_path.to_string_lossy().into_owned();
                if excluded_files.contains(&real_path) {
                    continue;
                }

                let normalized_path = real_path.replace('\\', "/");

                if normalized_path.contains("var/cache")
                    || normalized_path.contains("src/Test/Behat")
                {
                    continue;
                }

                let class = to_psr4(&root_path, &real_path, &namespace_prefix);

                if [
                    "Zenstruck\\Foundry\\Proxy",
                    "Zenstruck\\Foundry\\RepositoryProxy",
                    "Zenstruck\\Foundry\\RepositoryAssertions",
                ]
                .contains(&class.as_str())
                {
                    // do not load legacy Proxy: prevents deprecations in tests.
                    continue;
                }

                // remove all files which are not class / interface / traits
                let Some(reflection) = self.classes.reflection_class(&class) else {
                    continue;
                };

                if !is_instantiable(&reflection) {
                    // remove abstract classes / interfaces / traits
                    continue;
                }

                classes.push(class);
            }
        }

        classes.sort();

        Ok(classes)
    }

    /// `getDefinedNamespaces()`: each PSR-4 prefix with its directory,
    /// trimmed.
    fn get_defined_namespaces(composer_config: &PhpArray) -> Vec<(String, String)> {
        autoload(composer_config, "psr-4")
            .iter()
            .map(|(prefix, root_fragment)| {
                (
                    String::from_utf8_lossy(&prefix.bytes())
                        .trim_matches('\\')
                        .to_owned(),
                    text(root_fragment).trim_matches('/').to_owned(),
                )
            })
            .collect()
    }

    /// `excludedFiles()`.
    fn excluded_files(&self, composer_config: &PhpArray) -> Vec<String> {
        autoload(composer_config, "files")
            .values()
            .map(|file| format!("{}/{}", self.kernel_root_dir, text(file)))
            .collect()
    }

    /// `getComposerConfiguration()`.
    fn get_composer_configuration(&self) -> Result<PhpArray, Thrown> {
        let composer_config_file_path = format!("{}/composer.json", self.kernel_root_dir);
        if !Path::new(&composer_config_file_path).is_file() {
            return Ok(PhpArray::new());
        }

        let contents = fs::read(&composer_config_file_path).unwrap_or_default();
        match decode_assoc(&contents, 512, false) {
            Ok(Value::Array(config)) => Ok(config),
            Ok(_) => Ok(PhpArray::new()),
            Err(e) => Err(Thrown::new("JsonException", e.message(), e.code())),
        }
    }
}

/// `$composerConfig['autoload'][$key] ?? []`.
fn autoload(composer_config: &PhpArray, key: &str) -> PhpArray {
    composer_config
        .get(&Key::from("autoload"))
        .and_then(Value::as_array)
        .and_then(|autoload| autoload.get(&Key::from(key)))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn text(value: &Value) -> String {
    value
        .to_php_string()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned())
}

/// `toPSR4($rootPath, $fileInfo, $namespacePrefix)`.
fn to_psr4(root_path: &str, real_path: &str, namespace_prefix: &str) -> String {
    // /app/src/Bundle/Maker/Factory/NoPersistenceObjectsAutoCompleter.php => /Bundle/Maker/Factory/NoPersistenceObjectsAutoCompleter
    let relative_file_name_without_extension = real_path.replace(root_path, "").replace(".php", "");

    format!(
        "{namespace_prefix}{}",
        relative_file_name_without_extension.replace('/', "\\")
    )
}

/// `new \RegexIterator(new \RecursiveIteratorIterator(new
/// \RecursiveDirectoryIterator($rootPath)), '/\.php$/')`: the files
/// whose path ends with `.php`, symbolic links to directories not
/// followed.
fn php_files(root_path: &Path) -> Result<Vec<PathBuf>, Thrown> {
    let unreadable = || {
        Thrown::new(
            "UnexpectedValueException",
            format!(
                "RecursiveDirectoryIterator::__construct({}): Failed to open directory: No such file or directory",
                root_path.display()
            ),
            0,
        )
    };
    let mut files = Vec::new();
    let mut pending = vec![root_path.to_path_buf()];
    let mut first = true;
    while let Some(directory) = pending.pop() {
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(_) if first => return Err(unreadable()),
            Err(_) => continue,
        };
        first = false;
        for entry in entries.flatten() {
            let path = entry.path();
            let is_directory = entry.file_type().is_ok_and(|kind| kind.is_dir());
            if is_directory {
                pending.push(path);
            } else if path.to_string_lossy().ends_with(".php") {
                files.push(path);
            }
        }
    }
    Ok(files)
}
