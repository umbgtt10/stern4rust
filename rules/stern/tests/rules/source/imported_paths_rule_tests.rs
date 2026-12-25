// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A file's `use` statements are its list of dependencies. A path written inline
// at the call site is a dependency that never reaches that list.
//
// One imported segment stays legal, and that is the rule's shape rather than a
// concession: `use std::fs` followed by `fs::read_to_string` states the route
// once and still names the module where the reader needs it.

use stern4rust::reporting::offence::Offence;
use stern4rust::rule::Rule;
use stern4rust::source::source_file::SourceFile;
use stern4rust_rules::rules::source::imported_paths_rule::ImportedPathsRule;

fn check(path: &str, body: &str) -> Vec<Offence> {
    ImportedPathsRule::new().check(&SourceFile::new(path, body))
}

#[test]
fn check_of_a_call_inside_a_proptest_body_reports_it() {
    // Arrange & Act
    let found = check(
        "tests/a_tests.rs",
        "proptest! {\n    #[test]\n    fn t(a in 0..1u8) {\n        prop_assert!(std::env::args().count() > usize::from(a));\n    }\n}\n",
    );

    // Assert
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].line(), 4);
    assert_eq!(found[0].subject(), Some("std::env::args"));
    assert_eq!(
        found[0].correction(),
        "add `use std::env;` and call `env::args`"
    );
}

// An assertion's arguments are where a test file reaches for a path most.
#[test]
fn check_of_a_call_inside_an_assertion_reports_it() {
    // Arrange & Act
    let found = check(
        "tests/a_tests.rs",
        "fn outer() {\n    assert_eq!(std::string::String::from(\"a\"), \"a\");\n}\n",
    );

    // Assert
    assert_eq!(
        found
            .iter()
            .map(|offence| (offence.line(), offence.correction()))
            .collect::<Vec<_>>(),
        [(2, "add `use std::string::String;` and call `String::from`")]
    );
}

#[test]
fn check_of_a_call_qualified_by_an_imported_module_finds_nothing() {
    // Arrange & Act
    let found = check(
        "src/a.rs",
        "use std::fs;\n\nfn outer() {\n    let _ = fs::read_to_string(\"\");\n}\n",
    );

    // Assert
    assert!(found.is_empty(), "expected none, got {found:?}");
}

#[test]
fn check_of_a_generic_argument_reached_through_a_path_reports_it() {
    // Arrange & Act
    let found = check(
        "src/a.rs",
        "fn outer() -> Option<std::path::PathBuf> {\n    None\n}\n",
    );

    // Assert
    assert_eq!(found.len(), 1, "expected one, got {found:?}");
}

// The correction keeps `env` rather than proposing a bare `args()`.
#[test]
fn check_of_a_macro_reached_through_a_path_names_the_import_to_add() {
    // Arrange & Act
    let found = check("src/a.rs", "fn outer() -> Vec<u8> {\n    std::vec![1]\n}\n");

    // Assert
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].line(), 2);
    assert_eq!(found[0].subject(), Some("std::vec"));
    assert_eq!(found[0].correction(), "add `use std::vec;` and call `vec!`");
}

#[test]
fn check_of_a_multi_segment_call_names_the_import_to_add() {
    // Arrange & Act
    let found = check(
        "src/a.rs",
        "fn outer() {\n    let _ = std::env::args();\n}\n",
    );

    // Assert
    assert_eq!(
        found[0].correction(),
        "add `use std::env;` and call `env::args`"
    );
}

#[test]
fn check_of_a_parameter_type_reached_through_a_path_reports_it() {
    // Arrange & Act
    let found = check("src/a.rs", "fn outer(_p: std::path::PathBuf) {}\n");

    // Assert
    assert_eq!(found.len(), 1, "expected one, got {found:?}");
}

#[test]
fn check_of_a_path_qualified_call_reports_it() {
    // Arrange & Act
    let found = check(
        "src/a.rs",
        "fn outer() {\n    let _ = syn::parse_file(\"\");\n}\n",
    );

    // Assert
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line(), 2);
    assert_eq!(found[0].rule(), "imported-paths");
    assert_eq!(found[0].subject(), Some("syn::parse_file"));
    assert_eq!(
        found[0].correction(),
        "add `use syn::parse_file;` and call `parse_file`"
    );
}

#[test]
fn check_of_a_pattern_reached_through_a_path_names_the_import_to_add() {
    // Arrange & Act
    let found = check(
        "src/a.rs",
        "fn outer(item: u8) -> bool {\n    if let syn::Item::Fn(_) = item {\n        return true;\n    }\n    false\n}\n",
    );

    // Assert
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].line(), 2);
    assert_eq!(found[0].subject(), Some("syn::Item::Fn"));
    assert_eq!(
        found[0].correction(),
        "add `use syn::Item;` and call `Item::Fn`"
    );
}

#[test]
fn check_of_a_return_type_reached_through_a_path_reports_it() {
    // Arrange & Act
    let found = check(
        "src/a.rs",
        "fn outer() -> std::io::Result<()> {\n    Ok(())\n}\n",
    );

    // Assert
    assert_eq!(found.len(), 1, "expected one, got {found:?}");
    assert_eq!(
        found[0].correction(),
        "add `use std::io;` and call `io::Result`"
    );
}

// Unlike single-implemented-type, tests/ is not exempt: a test file has the
// same reader and the same list of dependencies at its top.
#[test]
fn check_of_a_test_file_reports_it_too() {
    // Arrange & Act
    let found = check(
        "tests/a_tests.rs",
        "#[test]\nfn t() {\n    let _ = syn::parse_file(\"\");\n}\n",
    );

    // Assert
    assert_eq!(found.len(), 1);
}

#[test]
fn check_of_a_trait_implemented_through_a_path_reports_it() {
    // Arrange & Act
    let found = check(
        "src/a.rs",
        "struct Widget;\n\nimpl std::fmt::Display for Widget {}\n",
    );

    // Assert
    assert_eq!(found.len(), 1, "expected one, got {found:?}");
}

#[test]
fn check_of_a_type_qualified_associated_type_finds_nothing() {
    // Arrange & Act
    let found = check(
        "src/a.rs",
        "use std::iter::Iterator;\n\nfn outer() -> <Vec<u8> as Iterator>::Item {\n    todo!()\n}\n",
    );

    // Assert
    assert!(
        found.is_empty(),
        "an uppercase-initial qualifier is a type, not a route, got {found:?}"
    );
}

#[test]
fn check_of_a_type_qualified_by_an_imported_module_finds_nothing() {
    // Arrange & Act
    let found = check(
        "src/a.rs",
        "use std::io;\n\nfn outer() -> io::Result<()> {\n    Ok(())\n}\n",
    );

    // Assert
    assert!(
        found.is_empty(),
        "one imported segment is the rule's shape in type position too, got {found:?}"
    );
}

#[test]
fn check_of_a_use_statement_itself_finds_nothing() {
    // Arrange & Act
    let found = check("src/a.rs", "use std::path::PathBuf;\n\nfn outer() {}\n");

    // Assert
    assert!(
        found.is_empty(),
        "the import list is where paths belong, got {found:?}"
    );
}

#[test]
fn check_of_an_imported_type_finds_nothing() {
    // Arrange & Act
    let found = check(
        "src/a.rs",
        "use std::path::PathBuf;\n\nfn outer(_p: PathBuf) {}\n",
    );

    // Assert
    assert!(found.is_empty(), "expected none, got {found:?}");
}

#[test]
fn check_of_an_unparseable_file_finds_nothing() {
    // Arrange & Act
    let found = check("src/a.rs", "fn broken( {\n");

    // Assert
    assert!(found.is_empty(), "expected none, got {found:?}");
}

// Every call, not the first one in the file: the report is meant to be worked
// through in one pass.
#[test]
fn check_reports_every_offending_call() {
    // Arrange & Act
    let found = check(
        "src/a.rs",
        "fn outer() {\n    let _ = syn::parse_file(\"\");\n    let _ = std::env::args();\n}\n",
    );

    // Assert
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].line(), 2);
    assert_eq!(found[1].line(), 3);
}

#[test]
fn is_configured_for_a_rule_that_needs_nothing_returns_true() {
    // Arrange & Act
    let configured = ImportedPathsRule::new().is_configured();

    // Assert
    assert!(configured);
}

#[test]
fn name_is_imported_paths() {
    // Arrange & Act
    let name = ImportedPathsRule::new().name();

    // Assert
    assert_eq!(name, "imported-paths");
}

// A rule that is always configured has nothing to ask for, and says so rather
// than inventing a requirement it does not have.
#[test]
fn requirement_of_a_rule_that_needs_nothing_is_none() {
    // Arrange & Act
    let requirement = ImportedPathsRule::new().requirement();

    // Assert
    assert!(requirement.is_none());
}
