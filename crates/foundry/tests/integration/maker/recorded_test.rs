//! `make:factory` for each fixture class, against what PHP writes
//! (`data/makers.json`, `scripts/record.sh makers`).
//!
//! Upstream: none

use std::collections::BTreeMap;
use std::fs;

use php2rs_compatibility_tools::hash::{Output, hash};
use php2rs_zenstruck_foundry::maker::factory::no_persistence_objects_auto_completer::NoPersistenceObjectsAutoCompleter;
use rstest::rstest;
use serde_json::Value as Json;
use symfony_console::tester::command_tester::ExecuteOptions;

use super::{MakerTest, files, input, remove_dir, temp_file};
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::reflected_classes::{self, MAKERS};
use crate::kernel::{Persistence, ROOT};

const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\Maker\\RecordedTest";
const ENVIRONMENT: &str = "maker_no_hints";
const NON_INTERACTIVE: ExecuteOptions = ExecuteOptions {
    interactive: Some(false),
    decorated: None,
    verbosity: None,
};

/// The recorded files, path to text.
fn recorded_files(json: &Json) -> BTreeMap<String, String> {
    json.as_object()
        .expect("files")
        .iter()
        .map(|(path, text)| (path.clone(), text.as_str().expect("text").to_owned()))
        .collect()
}

/// A display without the spaces that fill the lines of a block up to the
/// width of the terminal.
fn trimmed(display: &str) -> String {
    display
        .replace(&*ROOT, "ROOT")
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The classes one after the other, with the options of a run.
#[rstest]
#[case::required_fields(0, &[])]
#[case::all_fields(1, &["--all-fields"])]
#[case::no_persistence(2, &["--no-persistence"])]
#[case::all_fields_no_persistence(3, &["--all-fields", "--no-persistence"])]
fn writes_what_php_writes(#[case] run: usize, #[case] options: &[&str]) {
    let run = &MAKERS["runs"][run];
    assert_eq!(serde_json::json!(options), run[0]);

    let test = MakerTest::new(CLASS, Persistence::OrmAndMongo);
    let mut tester = test.command_tester("make:factory", Some(ENVIRONMENT));
    let mut known = BTreeMap::new();
    let mut differences = Vec::new();
    for result in run[1].as_array().expect("results") {
        let class = result[0].as_str().expect("a class");
        let actual = match tester.try_execute(input("class", class, options), NON_INTERACTIVE) {
            Ok(_) => vec!["display".to_owned(), trimmed(&tester.display())],
            Err(e) => vec![
                "throws".to_owned(),
                e.class.clone(),
                trimmed(&e.message.to_string_lossy()),
            ],
        };
        let expected: Vec<String> = result[1]
            .as_array()
            .expect("a result")
            .iter()
            .map(|text| trimmed(text.as_str().expect("text")))
            .collect();
        if expected != actual {
            differences.push(format!("{class}: PHP {expected:?}, Rust {actual:?}"));
        }

        let mut written: BTreeMap<String, String> = files(&temp_file("")).into_iter().collect();
        written.retain(|path, _| !known.contains_key(path));
        let expected = recorded_files(&result[2]);
        if expected != written {
            differences.push(format!("{class}: PHP {expected:#?}, Rust {written:#?}"));
        }
        known.extend(written);
    }
    assert!(
        differences.is_empty(),
        "{} differences:\n{}",
        differences.len(),
        differences.join("\n")
    );
}

/// The choice "All".
#[rstest]
#[case::orm("orm", Persistence::Orm)]
#[case::mongo("mongo", Persistence::Mongo)]
#[case::orm_mongo("orm_mongo", Persistence::OrmAndMongo)]
fn all_writes_what_php_writes(#[case] name: &str, #[case] persistence: Persistence) {
    let test = MakerTest::new(CLASS, persistence);
    let mut tester = test.command_tester("make:factory", Some(ENVIRONMENT));
    ok(tester.try_execute(input("class", "All", &[]), NON_INTERACTIVE));

    let written: BTreeMap<String, String> = files(&temp_file(""))
        .into_iter()
        .map(|(path, text)| {
            let sha1 = hash(b"sha1", text.as_bytes(), Output::Hex).expect("SHA-1");
            (path, sha1.to_string_lossy().into_owned())
        })
        .collect();
    assert_eq!(recorded_files(&MAKERS["all"][name]), written);
}

/// `NoPersistenceObjectsAutoCompleter::getAutocompleteValues()`.
#[test]
fn autocompletes_the_classes_php_autocompletes() {
    let _test = MakerTest::new(CLASS, Persistence::Orm);
    reflected_classes::declare();
    // a project of its own: files with the names of the fixtures' ones
    let project = format!("{}/autocomplete", *ROOT);
    for class in MAKERS["classes"].as_array().expect("classes") {
        if let Some(file) = class["file"].as_str()
            && let Some(file) = file.strip_prefix("ROOT/project")
        {
            let file = format!("{project}{file}");
            let (directory, _) = file.rsplit_once('/').expect("a directory");
            fs::create_dir_all(directory).unwrap();
            fs::write(file, b"").unwrap();
        }
    }
    let composer = MAKERS["autocomplete"][0].as_str().expect("composer.json");
    fs::write(format!("{project}/composer.json"), composer).unwrap();

    let values = NoPersistenceObjectsAutoCompleter::new(project.clone()).get_autocomplete_values();
    remove_dir(project.as_ref());

    assert_eq!(MAKERS["autocomplete"][1], serde_json::json!(ok(values)));
}
